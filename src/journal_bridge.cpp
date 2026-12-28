#include "journal_bridge.h"

#include <QDir>
#include <QFile>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QStandardPaths>

JournalBridge::JournalBridge(QObject* parent)
    : QObject(parent)
{
    QString directory = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation);
    if (directory.isEmpty()) {
        directory = QDir::homePath();
    }
    QDir().mkpath(directory);
    m_journalPath = directory + QStringLiteral("/journal.json");
}

QVariantMap JournalBridge::parseResponse(char* response) const
{
    if (!response) {
        QVariantMap error;
        error.insert(QStringLiteral("ok"), false);
        error.insert(QStringLiteral("error"), QStringLiteral("No response"));
        return error;
    }
    const QByteArray json(response);
    cj_free_string(response);
    const QJsonDocument document = QJsonDocument::fromJson(json);
    if (!document.isObject()) {
        QVariantMap error;
        error.insert(QStringLiteral("ok"), false);
        error.insert(QStringLiteral("error"), QStringLiteral("Invalid response"));
        return error;
    }
    return document.object().toVariantMap();
}

QVariantList JournalBridge::list() const
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QVariantMap response = parseResponse(cj_journal_list(path.constData()));
    if (!response.value(QStringLiteral("ok")).toBool()) {
        return {};
    }
    return response.value(QStringLiteral("result")).toList();
}

QVariantMap JournalBridge::addCard(const QByteArray& data, const QString& uid, int reads)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray uidBytes = uid.toUtf8();
    const char* uidPointer = uid.isEmpty() ? nullptr : uidBytes.constData();
    return parseResponse(cj_journal_add_card(
        path.constData(),
        reinterpret_cast<const unsigned char*>(data.constData()),
        static_cast<size_t>(data.size()),
        uidPointer,
        reads));
}

bool JournalBridge::remove(const QString& id)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray idBytes = id.toUtf8();
    const QVariantMap response = parseResponse(cj_journal_remove(path.constData(), idBytes.constData()));
    return response.value(QStringLiteral("ok")).toBool();
}

QVariantMap JournalBridge::cardFromNdef(const QByteArray& data)
{
    return parseResponse(cj_card_from_ndef(
        reinterpret_cast<const unsigned char*>(data.constData()),
        static_cast<size_t>(data.size())));
}

QVariantMap JournalBridge::markDiscovery(const QString& id, const QString& eventId, const QString& status)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray idBytes = id.toUtf8();
    const QByteArray eventBytes = eventId.toUtf8();
    const QByteArray statusBytes = status.toUtf8();
    const char* eventPointer = eventId.isEmpty() ? nullptr : eventBytes.constData();
    return parseResponse(cj_journal_mark_discovery(
        path.constData(), idBytes.constData(), eventPointer, statusBytes.constData()));
}

QVariantMap JournalBridge::solveAltcha(const QVariantMap& challenge)
{
    const QByteArray json = QJsonDocument(QJsonObject::fromVariantMap(challenge)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_solve_altcha(json.constData()));
}

QVariantMap JournalBridge::updatePlayer(const QVariantMap& fields)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    QJsonObject object;
    for (auto it = fields.constBegin(); it != fields.constEnd(); ++it) {
        if (!it.value().isValid() || it.value().isNull()) {
            object.insert(it.key(), QJsonValue(QJsonValue::Null));
        } else {
            object.insert(it.key(), QJsonValue::fromVariant(it.value()));
        }
    }
    const QByteArray json = QJsonDocument(object).toJson(QJsonDocument::Compact);
    return parseResponse(cj_journal_update_player(path.constData(), json.constData()));
}

QVariantMap JournalBridge::updateCollections(const QVariantList& refs)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray json = QJsonDocument(QJsonArray::fromVariantList(refs)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_journal_update_collections(path.constData(), json.constData()));
}

QVariantMap JournalBridge::setFavourite(const QString& id, bool favourite, bool pending)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray idBytes = id.toUtf8();
    return parseResponse(cj_journal_set_favourite(
        path.constData(), idBytes.constData(), favourite ? 1 : 0, pending ? 1 : 0));
}

QVariantMap JournalBridge::setCollections(const QString& id, const QVariantList& refs)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray idBytes = id.toUtf8();
    const QByteArray json = QJsonDocument(QJsonArray::fromVariantList(refs)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_journal_set_collections(path.constData(), idBytes.constData(), json.constData()));
}

QVariantMap JournalBridge::joinTeam(const QVariantMap& card)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray json = QJsonDocument(QJsonObject::fromVariantMap(card)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_journal_join_team(path.constData(), json.constData()));
}

QVariantMap JournalBridge::readSection(const QString& section) const
{
    QFile file(m_journalPath);
    if (!file.open(QIODevice::ReadOnly)) {
        return {};
    }
    const QJsonDocument document = QJsonDocument::fromJson(file.readAll());
    if (!document.isObject()) {
        return {};
    }
    return document.object().value(section).toObject().toVariantMap();
}

QVariantMap JournalBridge::player() const
{
    return readSection(QStringLiteral("player"));
}

QVariantMap JournalBridge::settings() const
{
    return readSection(QStringLiteral("settings"));
}

QVariantList JournalBridge::collections() const
{
    QFile file(m_journalPath);
    if (!file.open(QIODevice::ReadOnly)) {
        return {};
    }
    const QJsonDocument document = QJsonDocument::fromJson(file.readAll());
    if (!document.isObject()) {
        return {};
    }
    return document.object().value(QStringLiteral("collections")).toArray().toVariantList();
}
