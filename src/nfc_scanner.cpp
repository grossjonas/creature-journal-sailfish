#include "nfc_scanner.h"

#include "journal_bridge.h"

#include <QDBusAbstractInterface>
#include <QDBusArgument>
#include <QDBusConnection>
#include <QDBusInterface>
#include <QDBusMessage>
#include <QDBusObjectPath>
#include <QDBusPendingCall>
#include <QDBusPendingCallWatcher>
#include <QDBusVariant>
#include <QDebug>
#include <QTimer>
#include <memory>

namespace {
const QString NFC_SERVICE = QStringLiteral("org.sailfishos.nfc.daemon");
const QString NFC_DAEMON_INTERFACE = QStringLiteral("org.sailfishos.nfc.Daemon");
const QString NFC_ADAPTER_INTERFACE = QStringLiteral("org.sailfishos.nfc.Adapter");
const QString NFC_TAG_INTERFACE = QStringLiteral("org.sailfishos.nfc.Tag");
const QString NFC_NDEF_INTERFACE = QStringLiteral("org.sailfishos.nfc.NDEF");

bool replyOk(const QDBusMessage& message)
{
    return message.type() == QDBusMessage::ReplyMessage;
}

QString replyError(const QDBusMessage& message)
{
    if (!message.errorMessage().isEmpty()) {
        return message.errorMessage();
    }
    if (!message.errorName().isEmpty()) {
        return message.errorName();
    }
    return QStringLiteral("NFC D-Bus request failed");
}

QVariant argument(const QDBusMessage& message, int index)
{
    const QList<QVariant> arguments = message.arguments();
    return index >= 0 && index < arguments.size() ? arguments.at(index) : QVariant();
}

QByteArray bytesFrom(const QVariant& value)
{
    return qdbus_cast<QByteArray>(value);
}

QList<QDBusObjectPath> pathsFrom(const QVariant& value)
{
    return qdbus_cast<QList<QDBusObjectPath> >(value);
}

QString uidFromParameters(const QVariantMap& parameters)
{
    QVariant value = parameters.value(QStringLiteral("NFCID1"));
    if (value.userType() == qMetaTypeId<QDBusVariant>()) {
        value = qdbus_cast<QDBusVariant>(value).variant();
    }
    const QByteArray bytes = bytesFrom(value);
    if (bytes.size() != 4 && bytes.size() != 7 && bytes.size() != 10) {
        return {};
    }
    return QString::fromLatin1(bytes.toHex());
}

int counterFromBytes(const QByteArray& bytes)
{
    if (bytes.size() < 3) {
        return -1;
    }
    const quint32 value = static_cast<quint8>(bytes.at(0))
        | (static_cast<quint32>(static_cast<quint8>(bytes.at(1))) << 8)
        | (static_cast<quint32>(static_cast<quint8>(bytes.at(2))) << 16);
    return static_cast<int>(value);
}
}

NfcScanner::NfcScanner(JournalBridge* journal, QObject* parent)
    : QObject(parent), m_journal(journal), m_daemon(nullptr), m_adapter(nullptr),
      m_tag(nullptr), m_ndef(nullptr), m_pollTimer(new QTimer(this)),
      m_timeoutTimer(new QTimer(this)), m_scanning(false), m_polling(false),
      m_generation(0), m_pendingReads(-1)
{
    m_pollTimer->setInterval(500);
    connect(m_pollTimer, &QTimer::timeout, this, [this]() { pollTags(m_generation); });
    m_timeoutTimer->setSingleShot(true);
    m_timeoutTimer->setInterval(60000);
    connect(m_timeoutTimer, &QTimer::timeout, this, [this]() {
        fail(QStringLiteral("NFC scan timed out"));
    });
}

void NfcScanner::scan()
{
    qDebug() << "NfcScanner::scan()";
    if (m_scanning) {
        qDebug() << "NfcScanner::scan() already in progress";
        return;
    }
    stop();
    m_pendingCard.clear();
    m_pendingUid.clear();
    m_pendingReads = -1;
    m_scanning = true;
    const quint64 generation = m_generation;
    m_timeoutTimer->start();
    emit scanStarted();
    requestAdapters(generation);
}

void NfcScanner::cancelScan()
{
    if (!m_scanning) {
        return;
    }
    stop();
    m_pendingCard.clear();
    m_pendingUid.clear();
    m_pendingReads = -1;
    emit scanDiscarded();
}

void NfcScanner::saveScannedCard()
{
    if (m_pendingCard.isEmpty()) {
        emit scanFailed(QStringLiteral("No scanned card"));
        return;
    }
    const QVariantMap saved = m_journal->addCard(m_pendingCard, m_pendingUid, m_pendingReads);
    if (!saved.value(QStringLiteral("ok")).toBool()) {
        emit scanFailed(saved.value(QStringLiteral("error")).toString());
        return;
    }
    m_pendingCard.clear();
    m_pendingUid.clear();
    m_pendingReads = -1;
    emit cardSaved(saved.value(QStringLiteral("result")).toMap());
}

void NfcScanner::discardScannedCard()
{
    m_pendingCard.clear();
    m_pendingUid.clear();
    m_pendingReads = -1;
    emit scanDiscarded();
}

void NfcScanner::call(QDBusAbstractInterface* interface, const QString& method,
    const QVariantList& arguments, const ReplyHandler& handler)
{
    QDBusPendingCallWatcher* watcher = new QDBusPendingCallWatcher(
        interface->asyncCallWithArgumentList(method, arguments), this);
    const auto handled = std::make_shared<bool>(false);
    const auto complete = [handler, handled](QDBusPendingCallWatcher* finished) {
        if (*handled) {
            return;
        }
        *handled = true;
        const QDBusMessage message = finished->reply();
        finished->deleteLater();
        handler(message);
    };
    connect(watcher, &QDBusPendingCallWatcher::finished, this,
        [complete](QDBusPendingCallWatcher* finished) { complete(finished); });
    if (watcher->isFinished()) {
        complete(watcher);
    }
}

void NfcScanner::requestAdapters(quint64 generation)
{
    qDebug() << "NfcScanner::requestAdapters()";
    m_daemon = new QDBusInterface(NFC_SERVICE, QStringLiteral("/"), NFC_DAEMON_INTERFACE,
        QDBusConnection::systemBus(), this);
    call(m_daemon, QStringLiteral("GetAdapters"), QVariantList(),
        [this, generation](const QDBusMessage& message) {
            if (!active(generation)) {
                return;
            }
            if (!replyOk(message)) {
                qDebug() << "NfcScanner::requestAdapters() error" << replyError(message);
                fail(replyError(message));
                return;
            }
            const QList<QDBusObjectPath> adapters = pathsFrom(argument(message, 0));
            if (adapters.isEmpty()) {
                qDebug() << "NfcScanner::requestAdapters() no adapters";
                fail(QStringLiteral("No NFC adapters found"));
                return;
            }
            qDebug() << "NfcScanner::requestAdapters() adapters:" << adapters.size();
            m_adapter = new QDBusInterface(NFC_SERVICE, adapters.first().path(),
                NFC_ADAPTER_INTERFACE, QDBusConnection::systemBus(), this);
            m_pollTimer->start();
            pollTags(generation);
        });
}

void NfcScanner::pollTags(quint64 generation)
{
    qDebug() << "NfcScanner::pollTags()";
    if (!active(generation) || !m_adapter || m_polling) {
        return;
    }
    m_polling = true;
    call(m_adapter, QStringLiteral("GetTags"), QVariantList(),
        [this, generation](const QDBusMessage& message) {
            if (!active(generation)) {
                return;
            }
            m_polling = false;
            if (!replyOk(message)) {
                qDebug() << "NfcScanner::pollTags() error" << replyError(message);
                fail(replyError(message));
                return;
            }
            const QList<QDBusObjectPath> tags = pathsFrom(argument(message, 0));
            if (tags.isEmpty()) {
                return;
            }
            qDebug() << "NfcScanner::pollTags() tags:" << tags.size();
            m_pollTimer->stop();
            readTag(tags.first().path(), generation);
        });
}

void NfcScanner::readTag(const QString& path, quint64 generation)
{
    m_tag = new QDBusInterface(NFC_SERVICE, path, NFC_TAG_INTERFACE,
        QDBusConnection::systemBus(), this);
    readRecords(generation);
}

void NfcScanner::readRecords(quint64 generation)
{
    call(m_tag, QStringLiteral("GetNdefRecords"), QVariantList(),
        [this, generation](const QDBusMessage& message) {
            if (!active(generation)) {
                return;
            }
            if (!replyOk(message)) {
                fail(replyError(message));
                return;
            }
            const QList<QDBusObjectPath> records = pathsFrom(argument(message, 0));
            if (records.isEmpty()) {
                fail(QStringLiteral("No NDEF records found"));
                return;
            }
            m_ndef = new QDBusInterface(NFC_SERVICE, records.first().path(),
                NFC_NDEF_INTERFACE, QDBusConnection::systemBus(), this);
            readUid(generation);
        });
}

void NfcScanner::readUid(quint64 generation)
{
    call(m_tag, QStringLiteral("GetPollParameters"), QVariantList(),
        [this, generation](const QDBusMessage& message) {
            if (!active(generation)) {
                return;
            }
            if (replyOk(message)) {
                const QVariantMap parameters = qdbus_cast<QVariantMap>(argument(message, 0));
                m_pendingUid = uidFromParameters(parameters);
            }
            readCounter(generation);
        });
}

void NfcScanner::readCounter(quint64 generation)
{
    QByteArray command;
    command.append(static_cast<char>(0x39));
    command.append(static_cast<char>(0x02));
    call(m_tag, QStringLiteral("Transceive"), QVariantList() << QVariant::fromValue(command),
        [this, generation](const QDBusMessage& message) {
            if (!active(generation)) {
                return;
            }
            m_pendingReads = -1;
            if (replyOk(message)) {
                m_pendingReads = counterFromBytes(bytesFrom(argument(message, 0)));
            }
            readData(generation);
        });
}

void NfcScanner::readData(quint64 generation)
{
    qDebug() << "NfcScanner::readData()";
    call(m_ndef, QStringLiteral("GetRawData"), QVariantList(),
        [this, generation](const QDBusMessage& message) {
            if (!active(generation)) {
                return;
            }
            if (!replyOk(message)) {
                qDebug() << "NfcScanner::readData() error" << replyError(message);
                fail(replyError(message));
                return;
            }
            const QByteArray data = bytesFrom(argument(message, 0));
            if (data.isEmpty()) {
                qDebug() << "NfcScanner::readData() empty record";
                fail(QStringLiteral("Empty NDEF record"));
                return;
            }
            qDebug() << "NfcScanner::readData() bytes:" << data.size();
            finishCard(data);
        });
}

void NfcScanner::finishCard(const QByteArray& data)
{
    const QVariantMap parsed = m_journal->cardFromNdef(data);
    if (!parsed.value(QStringLiteral("ok")).toBool()) {
        fail(parsed.value(QStringLiteral("error")).toString());
        return;
    }
    const QVariantMap result = parsed.value(QStringLiteral("result")).toMap();
    const QVariantMap creature = result.value(QStringLiteral("creature")).toMap();
    if (creature.value(QStringLiteral("is_team_card")).toBool()) {
        QVariantMap tagged = creature;
        tagged.insert(QStringLiteral("tag_uid"), m_pendingUid);
        tagged.insert(QStringLiteral("tag_reads"), m_pendingReads);
        stop();
        emit teamCardScanned(tagged);
        return;
    }
    m_pendingCard = QByteArray::fromBase64(result.value(QStringLiteral("card")).toString().toUtf8());
    if (m_pendingCard.isEmpty()) {
        fail(QStringLiteral("Scanned card is empty"));
        return;
    }
    stop();
    emit scanFinished(creature);
}

void NfcScanner::fail(const QString& message)
{
    qDebug() << "NfcScanner::fail()" << message;
    if (!m_scanning) {
        return;
    }
    stop();
    emit scanFailed(message);
}

void NfcScanner::stop()
{
    ++m_generation;
    m_scanning = false;
    m_polling = false;
    m_pollTimer->stop();
    m_timeoutTimer->stop();
    clearInterfaces();
}

void NfcScanner::clearInterfaces()
{
    delete m_ndef;
    m_ndef = nullptr;
    delete m_tag;
    m_tag = nullptr;
    delete m_adapter;
    m_adapter = nullptr;
    delete m_daemon;
    m_daemon = nullptr;
}

bool NfcScanner::active(quint64 generation) const
{
    return m_scanning && generation == m_generation;
}
