#ifndef SYNCSERVICE_H
#define SYNCSERVICE_H

#include <QObject>
#include <QStringList>
#include <QVariantMap>

class ApiClient;
class JournalBridge;
class PlayerService;

class SyncService : public QObject
{
    Q_OBJECT
public:
    SyncService(JournalBridge* journal, ApiClient* api, PlayerService* player, QObject* parent = nullptr);

    Q_INVOKABLE void sync();
    Q_INVOKABLE void reportDiscovery(const QString& creatureId);
    Q_INVOKABLE void setFavourite(const QString& creatureId, bool favourite);

signals:
    void syncFinished(int reported, int failed);
    void syncFailed(const QString& message);
    void creatureChanged(const QVariantMap& creature);
    void favouriteSyncFailed(const QString& message);

private slots:
    void discoveryFinished(const QVariantMap& reply, const QString& playerId, const QString& creatureId);
    void favouriteChanged(const QString& creatureId, const QVariantMap& reply, const QString& playerId);
    void requestFailed(const QString& operation, const QVariantMap& error);
    void playerInfoRefreshed(const QVariantMap& player);
    void refreshFailed(const QString& message);
    void eventsLoaded(const QVariantMap& events);
    void registrationFinished(const QVariantMap& player);
    void registrationFailed(const QString& message);

private:
    enum Phase {
        Idle,
        Register,
        Discoveries,
        Favourites,
        Player,
        Events
    };

    void startDiscoveries();
    void next();
    void nextFavourite();
    bool sendFavourite(const QVariantMap& creature);
    void refreshPlayer();
    void loadEvents();
    void finish();
    void fail(const QString& message);
    QVariantMap creature(const QString& id) const;
    bool syncWithCreaturedex() const;

    JournalBridge* m_journal;
    ApiClient* m_api;
    PlayerService* m_player;
    QStringList m_pending;
    QStringList m_favourites;
    int m_index;
    int m_favouriteIndex;
    int m_reported;
    int m_failed;
    QString m_currentId;
    QString m_currentFavouriteId;
    bool m_currentFavouriteValue;
    bool m_favouriteRequestFromSync;
    QString m_playerId;
    QString m_key;
    Phase m_phase;
    bool m_singleDiscovery;
    QString m_singleCreatureId;
};

#endif
