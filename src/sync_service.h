#ifndef SYNCSERVICE_H
#define SYNCSERVICE_H

#include <QObject>
#include <QStringList>
#include <QVariantMap>

class ApiClient;
class JournalBridge;

class SyncService : public QObject
{
    Q_OBJECT
public:
    SyncService(JournalBridge* journal, ApiClient* api, QObject* parent = nullptr);

    Q_INVOKABLE void sync();

signals:
    void syncFinished(int reported, int failed);
    void syncFailed(const QString& message);

private slots:
    void discoveryFinished(const QVariantMap& reply);
    void requestFailed(const QString& message);

private:
    void next();

    JournalBridge* m_journal;
    ApiClient* m_api;
    QStringList m_pending;
    int m_index;
    int m_reported;
    int m_failed;
    QString m_currentId;
    QString m_playerId;
    QString m_key;
    bool m_active;
};

#endif
