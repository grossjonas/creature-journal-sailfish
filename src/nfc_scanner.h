#ifndef NFCSCANNER_H
#define NFCSCANNER_H

#include <QObject>
#include <QByteArray>
#include <QString>
#include <QVariantList>
#include <QVariantMap>
#include <QtGlobal>
#include <functional>

class QDBusAbstractInterface;
class QDBusInterface;
class QDBusMessage;
class QTimer;
class JournalBridge;

class NfcScanner : public QObject
{
    Q_OBJECT
public:
    explicit NfcScanner(JournalBridge* journal, QObject* parent = nullptr);

    Q_INVOKABLE void scan();
    Q_INVOKABLE void cancelScan();
    Q_INVOKABLE void saveScannedCard();
    Q_INVOKABLE void discardScannedCard();

signals:
    void scanStarted();
    void scanFinished(const QVariantMap& creature);
    void cardSaved(const QVariantMap& creature);
    void scanDiscarded();
    void teamCardScanned(const QVariantMap& creature);
    void scanFailed(const QString& message);

private:
    typedef std::function<void(const QDBusMessage&)> ReplyHandler;

    void call(QDBusAbstractInterface* interface, const QString& method,
        const QVariantList& arguments, const ReplyHandler& handler);
    void requestAdapters(quint64 generation);
    void pollTags(quint64 generation);
    void readTag(const QString& path, quint64 generation);
    void readRecords(quint64 generation);
    void readUid(quint64 generation);
    void readCounter(quint64 generation);
    void readData(quint64 generation);
    void finishCard(const QByteArray& data);
    void fail(const QString& message);
    void stop();
    void clearInterfaces();
    bool active(quint64 generation) const;

    JournalBridge* m_journal;
    QDBusInterface* m_daemon;
    QDBusInterface* m_adapter;
    QDBusInterface* m_tag;
    QDBusInterface* m_ndef;
    QTimer* m_pollTimer;
    QTimer* m_timeoutTimer;
    bool m_scanning;
    bool m_polling;
    quint64 m_generation;
    QString m_pendingUid;
    int m_pendingReads;
    QByteArray m_pendingCard;
};

#endif
