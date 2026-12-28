#ifndef COLLECTIONCACHE_H
#define COLLECTIONCACHE_H

#include <QObject>
#include <QStringList>
#include <QVariantList>
#include <QVariantMap>

class ApiClient;
class JournalBridge;
class PlayerService;

class CollectionCache : public QObject
{
    Q_OBJECT
public:
    CollectionCache(ApiClient* api, JournalBridge* journal, PlayerService* player,
        QObject* parent = nullptr);

    Q_INVOKABLE void fetch(const QString& slug);
    Q_INVOKABLE QVariantMap get(const QString& slug) const;
    Q_INVOKABLE bool isFetching() const;

signals:
    void fetchStarted(const QString& slug);
    void collectionChanged(const QString& slug, const QVariantMap& collection);
    void fetchFinished(const QString& slug, const QVariantMap& collection);
    void fetchFailed(const QString& slug, const QString& message);

private slots:
    void collectionLoaded(const QString& slug, const QVariantMap& collection);
    void requestFailed(const QString& operation, const QString& message, int status,
        const QString& playerId, const QString& creatureId);
    void updateCollections(const QVariantList& refs);

private:
    void fetchNext();
    void finishFetch();

    ApiClient* m_api;
    JournalBridge* m_journal;
    PlayerService* m_player;
    QVariantMap m_collections;
    QStringList m_queue;
    QString m_currentSlug;
    bool m_fetching;
};

#endif
