#ifndef PLAYERSERVICE_H
#define PLAYERSERVICE_H

#include <QObject>
#include <QVariantList>
#include <QVariantMap>

class ApiClient;
class JournalBridge;

class PlayerService : public QObject
{
    Q_OBJECT
public:
    PlayerService(JournalBridge* journal, ApiClient* api, QObject* parent = nullptr);

    Q_INVOKABLE void registerPlayer();
    Q_INVOKABLE void refresh();
    Q_INVOKABLE void rename(const QString& username);
    Q_INVOKABLE void linkLegacyJournal();
    Q_INVOKABLE void joinTeam(const QVariantMap& card);
    Q_INVOKABLE QVariantMap player() const;

    void joinedTeam(const QVariantMap& card);
    bool noteCollections(const QVariantList& refs);
    bool credentials(QString* playerId, QString* key) const;

signals:
    void playerChanged(const QVariantMap& player);
    void playerInfoRefreshed(const QVariantMap& player);
    void usernameChanged(const QString& username);
    void journalLinkFinished(const QVariantMap& reply);
    void teamJoined(const QVariantMap& card);
    void collectionsChanged(const QVariantList& collections);
    void registrationFinished(const QVariantMap& player);
    void registrationFailed(const QString& message);
    void playerError(const QString& message);
    void refreshFailed(const QString& message);

private slots:
    void challengeFinished(const QVariantMap& challenge);
    void playerRegistered(const QVariantMap& reply);
    void playerInfoLoaded(const QVariantMap& info, const QString& playerId);
    void usernameRenamed(const QString& username, const QString& playerId);
    void journalLinked(const QVariantMap& reply, const QString& playerId);
    void teamDiscoveryFinished(const QVariantMap& reply, const QString& playerId, const QString& creatureId);
    void apiRequestFailed(const QString& operation, const QString& message, int status,
        const QString& playerId, const QString& creatureId);

private:
    QVariantMap publicPlayer(QVariantMap player) const;
    bool savePlayer(const QVariantMap& fields);

    JournalBridge* m_journal;
    ApiClient* m_api;
    bool m_registering;
    bool m_refreshing;
    bool m_renaming;
    bool m_linking;
    bool m_joiningTeam;
    QVariantMap m_teamCard;
    QVariantMap m_pendingTeamCard;
};

#endif
