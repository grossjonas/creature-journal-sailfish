#include "event_cache.h"

#include "api_client.h"
#include "journal_bridge.h"

EventCache::EventCache(ApiClient* api, JournalBridge* journal, QObject* parent)
    : QObject(parent), m_api(api), m_journal(journal), m_fetching(false), m_filling(false)
{
    reload();
    connect(m_api, &ApiClient::eventsLoaded, this, &EventCache::eventsLoaded);
    connect(m_api, &ApiClient::requestFailedFor, this, &EventCache::requestFailed);
    connect(m_journal, &JournalBridge::journalChanged, this, &EventCache::fillJournal);
    fillJournal();
}

QVariantList EventCache::events() const
{
    return m_events;
}

QVariantMap EventCache::get(const QString& eventId) const
{
    const QString normalized = eventId.toUpper();
    for (const QVariant& value : m_events) {
        const QVariantMap event = value.toMap();
        if (event.value(QStringLiteral("event_id")).toString().toUpper() == normalized) {
            return event;
        }
    }
    return {};
}

QString EventCache::eventIdForFind(qint64 timestamp, const QString& eventId) const
{
    return m_journal->eventIdForFind(timestamp, eventId);
}

void EventCache::fetch()
{
    if (m_fetching) {
        return;
    }
    m_fetching = true;
    emit fetchingChanged();
    emit fetchStarted();
    m_api->getEvents();
}

bool EventCache::isFetching() const
{
    return m_fetching;
}

void EventCache::eventsLoaded(const QVariantMap& events)
{
    const QVariantMap stored = m_journal->storeEvents(events);
    if (!stored.value(QStringLiteral("ok")).toBool()) {
        if (m_fetching) {
            m_fetching = false;
            emit fetchingChanged();
            emit fetchFailed(stored.value(QStringLiteral("error")).toString());
        }
        return;
    }
    reload();
    if (m_fetching) {
        m_fetching = false;
        emit fetchingChanged();
        emit fetchFinished();
    }
    emit eventsChanged(m_events);
    fillJournal();
}

void EventCache::requestFailed(const QString& operation, const QString& message, int status,
    const QString& playerId, const QString& creatureId)
{
    Q_UNUSED(status);
    Q_UNUSED(playerId);
    Q_UNUSED(creatureId);
    if (operation == QStringLiteral("getEvents") && m_fetching) {
        m_fetching = false;
        emit fetchingChanged();
        emit fetchFailed(message);
    }
}

void EventCache::fillJournal()
{
    if (m_filling) {
        return;
    }
    m_filling = true;
    const QVariantMap response = m_journal->fillEvents();
    m_filling = false;
    if (response.value(QStringLiteral("ok")).toBool()
        && response.value(QStringLiteral("result")).toMap().value(QStringLiteral("named")).toInt() > 0) {
        reload();
    }
}

void EventCache::reload()
{
    m_events = m_journal->eventCacheEvents();
}
