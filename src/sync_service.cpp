#include "sync_service.h"

#include "api_client.h"
#include "journal_bridge.h"

SyncService::SyncService(JournalBridge* journal, ApiClient* api, QObject* parent)
    : QObject(parent), m_journal(journal), m_api(api), m_index(0), m_reported(0), m_failed(0), m_active(false)
{
    connect(m_api, &ApiClient::discoveryFinished, this, &SyncService::discoveryFinished);
    connect(m_api, &ApiClient::requestFailed, this, &SyncService::requestFailed);
}

void SyncService::sync()
{
    m_active = false;
    m_pending.clear();
    m_index = 0;
    m_reported = 0;
    m_failed = 0;
    const QVariantMap player = m_journal->player();
    m_playerId = player.value(QStringLiteral("player_id")).toString();
    m_key = player.value(QStringLiteral("key")).toString();
    if (m_playerId.isEmpty() || m_key.isEmpty()) {
        emit syncFailed(QStringLiteral("No player registered"));
        return;
    }
    const QVariantList creatures = m_journal->list();
    for (const QVariant& value : creatures) {
        const QVariantMap creature = value.toMap();
        if (creature.value(QStringLiteral("is_team_card")).toBool()) {
            continue;
        }
        const QVariantList found = creature.value(QStringLiteral("found")).toList();
        for (const QVariant& entry : found) {
            const QVariantMap discovery = entry.toMap();
            if (discovery.value(QStringLiteral("sync")).toString() == QStringLiteral("pending")
                && !discovery.value(QStringLiteral("reporting")).toBool()) {
                m_pending.append(creature.value(QStringLiteral("creature_id_hex")).toString());
                break;
            }
        }
    }
    if (m_pending.isEmpty()) {
        emit syncFinished(0, 0);
        return;
    }
    m_active = true;
    next();
}

void SyncService::next()
{
    if (m_index >= m_pending.size()) {
        m_active = false;
        emit syncFinished(m_reported, m_failed);
        return;
    }
    m_currentId = m_pending.at(m_index);
    QVariantMap creature;
    const QVariantList creatures = m_journal->list();
    for (const QVariant& value : creatures) {
        const QVariantMap candidate = value.toMap();
        if (candidate.value(QStringLiteral("creature_id_hex")).toString() == m_currentId) {
            creature = candidate;
            break;
        }
    }
    if (creature.isEmpty()) {
        ++m_failed;
        ++m_index;
        next();
        return;
    }
    QVariantMap discovery;
    const QVariantList found = creature.value(QStringLiteral("found")).toList();
    for (const QVariant& entry : found) {
        const QVariantMap candidate = entry.toMap();
        if (candidate.value(QStringLiteral("sync")).toString() == QStringLiteral("pending")) {
            discovery = candidate;
            break;
        }
    }
    const qint64 scanTime = discovery.value(QStringLiteral("timestamp")).toLongLong() / 1000;
    const int reads = discovery.contains(QStringLiteral("reads"))
        ? discovery.value(QStringLiteral("reads")).toInt()
        : -1;
    m_api->discover(m_playerId, m_key, m_currentId, creature.value(QStringLiteral("secret")).toString(),
        discovery.value(QStringLiteral("uid")).toString(), reads, scanTime);
}

void SyncService::discoveryFinished(const QVariantMap& reply)
{
    if (!m_active) {
        return;
    }
    const bool counted = reply.value(QStringLiteral("alreadyCounted")).toBool()
        || reply.value(QStringLiteral("discovered")).toBool();
    const QString status = counted ? QStringLiteral("counted") : QStringLiteral("rejected");
    const QVariantMap saved = m_journal->markDiscovery(
        m_currentId, reply.value(QStringLiteral("event_id")).toString(), status);
    if (saved.value(QStringLiteral("ok")).toBool() && counted) {
        ++m_reported;
    } else {
        ++m_failed;
    }
    ++m_index;
    next();
}

void SyncService::requestFailed(const QString& message)
{
    if (!m_active) {
        return;
    }
    Q_UNUSED(message);
    ++m_failed;
    ++m_index;
    next();
}
