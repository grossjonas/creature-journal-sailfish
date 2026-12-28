#include "collection_cache.h"

#include "api_client.h"
#include "journal_bridge.h"
#include "player_service.h"

CollectionCache::CollectionCache(ApiClient* api, JournalBridge* journal, PlayerService* player,
    QObject* parent)
    : QObject(parent), m_api(api), m_journal(journal), m_player(player), m_fetching(false)
{
    const QVariantMap cached = m_journal->collectionCache();
    if (cached.value(QStringLiteral("ok")).toBool()) {
        m_collections = cached.value(QStringLiteral("result")).toMap();
    }
    connect(m_api, &ApiClient::collectionLoadedFor, this, &CollectionCache::collectionLoaded);
    connect(m_api, &ApiClient::requestFailedFor, this, &CollectionCache::requestFailed);
    connect(m_player, &PlayerService::collectionsChanged, this, &CollectionCache::updateCollections);
}

void CollectionCache::fetch(const QString& slug)
{
    const QString normalized = slug.toLower();
    if (normalized.isEmpty() || normalized == m_currentSlug || m_queue.contains(normalized)) {
        return;
    }
    m_queue.append(normalized);
    fetchNext();
}

QVariantMap CollectionCache::get(const QString& slug) const
{
    return m_collections.value(slug.toLower()).toMap();
}

bool CollectionCache::isFetching() const
{
    return m_fetching;
}

void CollectionCache::fetchNext()
{
    if (m_fetching || m_queue.isEmpty()) {
        return;
    }
    m_currentSlug = m_queue.takeFirst();
    m_fetching = true;
    emit fetchStarted(m_currentSlug);
    m_api->getCollection(m_currentSlug);
}

void CollectionCache::finishFetch()
{
    m_fetching = false;
    m_currentSlug.clear();
    fetchNext();
}

void CollectionCache::collectionLoaded(const QString& slug, const QVariantMap& collection)
{
    if (!m_fetching || slug.toLower() != m_currentSlug) {
        return;
    }
    const QVariantMap stored = m_journal->storeCollection(collection);
    if (!stored.value(QStringLiteral("ok")).toBool()) {
        emit fetchFailed(m_currentSlug, stored.value(QStringLiteral("error")).toString());
        finishFetch();
        return;
    }
    const QVariantMap parsed = stored.value(QStringLiteral("result")).toMap();
    m_collections.insert(m_currentSlug, parsed);
    const QVariantMap noted = m_journal->noteCollection(parsed);
    if (!noted.value(QStringLiteral("ok")).toBool()) {
        emit fetchFailed(m_currentSlug, noted.value(QStringLiteral("error")).toString());
        finishFetch();
        return;
    }
    QVariantMap reference;
    reference.insert(QStringLiteral("slug"), parsed.value(QStringLiteral("slug")));
    reference.insert(QStringLiteral("name"), parsed.value(QStringLiteral("name")));
    reference.insert(QStringLiteral("amount"), parsed.value(QStringLiteral("amount")));
    if (!m_player->noteCollections(QVariantList() << reference)) {
        emit fetchFailed(m_currentSlug, QStringLiteral("Could not save collection reference"));
        finishFetch();
        return;
    }
    emit collectionChanged(m_currentSlug, parsed);
    emit fetchFinished(m_currentSlug, parsed);
    finishFetch();
}

void CollectionCache::requestFailed(const QString& operation, const QString& message, int status,
    const QString& playerId, const QString& creatureId)
{
    Q_UNUSED(status);
    Q_UNUSED(playerId);
    Q_UNUSED(creatureId);
    if (operation != QStringLiteral("getCollection") || !m_fetching) {
        return;
    }
    const QString slug = m_currentSlug;
    m_fetching = false;
    m_currentSlug.clear();
    emit fetchFailed(slug, message);
    fetchNext();
}

void CollectionCache::updateCollections(const QVariantList& refs)
{
    for (const QVariant& value : refs) {
        const QVariantMap reference = value.toMap();
        QString slug = reference.value(QStringLiteral("slug")).toString();
        int amount = reference.value(QStringLiteral("amount")).toInt();
        if (slug.isEmpty() && value.type() == QVariant::String) {
            slug = value.toString();
            amount = 0;
        }
        slug = slug.toLower();
        if (slug.isEmpty()) {
            continue;
        }
        const QVariantMap cached = get(slug);
        const int cachedAmount = cached.value(QStringLiteral("amount")).toInt();
        if (cached.isEmpty() || (amount > 0 && cachedAmount != amount)) {
            fetch(slug);
        }
    }
}
