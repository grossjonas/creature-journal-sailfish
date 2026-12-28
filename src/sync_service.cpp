#include "sync_service.h"

#include "api_client.h"
#include "journal_bridge.h"
#include "player_service.h"

SyncService::SyncService(JournalBridge* journal, ApiClient* api, PlayerService* player, QObject* parent)
    : QObject(parent), m_journal(journal), m_api(api), m_player(player), m_index(0), m_favouriteIndex(0),
      m_reported(0), m_failed(0), m_currentFavouriteValue(false), m_favouriteRequestFromSync(false),
      m_phase(Idle), m_singleDiscovery(false)
{
    connect(m_api, &ApiClient::discoveryFinished, this, &SyncService::discoveryFinished);
    connect(m_api, &ApiClient::favouriteChanged, this, &SyncService::favouriteChanged);
    connect(m_api, &ApiClient::requestFailedDetailed, this, &SyncService::requestFailed);
    connect(m_api, &ApiClient::eventsLoaded, this, &SyncService::eventsLoaded);
    connect(m_player, &PlayerService::playerInfoRefreshed, this, &SyncService::playerInfoRefreshed);
    connect(m_player, &PlayerService::refreshFailed, this, &SyncService::refreshFailed);
    connect(m_player, &PlayerService::registrationFinished, this, &SyncService::registrationFinished);
    connect(m_player, &PlayerService::registrationFailed, this, &SyncService::registrationFailed);
}

QVariantMap SyncService::creature(const QString& id) const
{
    const QVariantList creatures = m_journal->list();
    for (const QVariant& value : creatures) {
        const QVariantMap candidate = value.toMap();
        if (candidate.value(QStringLiteral("creature_id_hex")).toString() == id) {
            return candidate;
        }
    }
    return {};
}

bool SyncService::syncWithCreaturedex() const
{
    const QVariantMap settings = m_journal->settings();
    return !settings.contains(QStringLiteral("sync_with_creaturedex"))
        || settings.value(QStringLiteral("sync_with_creaturedex")).toBool();
}

void SyncService::sync()
{
    if (m_phase != Idle || !m_currentFavouriteId.isEmpty()) {
        return;
    }
    m_singleDiscovery = false;
    m_singleCreatureId.clear();
    m_pending.clear();
    m_favourites.clear();
    m_index = 0;
    m_favouriteIndex = 0;
    m_reported = 0;
    m_failed = 0;
    m_currentId.clear();
    m_currentFavouriteId.clear();
    m_favouriteRequestFromSync = false;
    if (!m_player->credentials(&m_playerId, &m_key)) {
        m_phase = Register;
        m_player->registerPlayer();
        return;
    }
    startDiscoveries();
}

void SyncService::reportDiscovery(const QString& creatureId)
{
    if (m_phase != Idle || !m_currentFavouriteId.isEmpty()) {
        emit syncFailed(QStringLiteral("Sync already running"));
        return;
    }
    m_singleDiscovery = true;
    m_singleCreatureId = creatureId;
    m_pending.clear();
    m_favourites.clear();
    m_index = 0;
    m_favouriteIndex = 0;
    m_reported = 0;
    m_failed = 0;
    m_currentId.clear();
    m_currentFavouriteId.clear();
    m_favouriteRequestFromSync = false;
    if (!m_player->credentials(&m_playerId, &m_key)) {
        m_phase = Register;
        m_player->registerPlayer();
        return;
    }
    startDiscoveries();
}

void SyncService::startDiscoveries()
{
    if (!m_player->credentials(&m_playerId, &m_key)) {
        fail(QStringLiteral("No player registered"));
        return;
    }
    m_player->linkLegacyJournal();
    const QVariantList creatures = m_journal->list();
    for (const QVariant& value : creatures) {
        const QVariantMap creature = value.toMap();
        const QString id = creature.value(QStringLiteral("creature_id_hex")).toString();
        if (m_singleDiscovery && id != m_singleCreatureId) {
            continue;
        }
        if (creature.value(QStringLiteral("is_team_card")).toBool()) {
            continue;
        }
        const QVariantList found = creature.value(QStringLiteral("found")).toList();
        for (const QVariant& entry : found) {
            const QVariantMap discovery = entry.toMap();
            if (discovery.value(QStringLiteral("sync")).toString() == QStringLiteral("pending")
                && !discovery.value(QStringLiteral("reporting")).toBool()) {
                m_pending.append(id);
                break;
            }
        }
    }
    m_phase = Discoveries;
    next();
}

void SyncService::next()
{
    if (m_phase != Discoveries) {
        return;
    }
    if (m_index >= m_pending.size()) {
        if (m_singleDiscovery) {
            finish();
            return;
        }
        m_favourites.clear();
        const QVariantList creatures = m_journal->list();
        for (const QVariant& value : creatures) {
            const QVariantMap creature = value.toMap();
            if (creature.value(QStringLiteral("favourite_pending")).toBool()) {
                m_favourites.append(creature.value(QStringLiteral("creature_id_hex")).toString());
            }
        }
        m_favouriteIndex = 0;
        m_phase = Favourites;
        nextFavourite();
        return;
    }
    m_currentId = m_pending.at(m_index);
    const QVariantMap current = creature(m_currentId);
    if (current.isEmpty()) {
        ++m_failed;
        ++m_index;
        next();
        return;
    }
    QVariantMap discovery;
    const QVariantList found = current.value(QStringLiteral("found")).toList();
    for (const QVariant& entry : found) {
        const QVariantMap candidate = entry.toMap();
        if (candidate.value(QStringLiteral("sync")).toString() == QStringLiteral("pending")
            && !candidate.value(QStringLiteral("reporting")).toBool()) {
            discovery = candidate;
            break;
        }
    }
    if (discovery.isEmpty()) {
        ++m_index;
        next();
        return;
    }
    if (!current.value(QStringLiteral("verified")).toBool()) {
        m_journal->markDiscovery(m_currentId, QString(), QStringLiteral("rejected"));
        ++m_failed;
        ++m_index;
        next();
        return;
    }
    const qint64 scanTime = discovery.value(QStringLiteral("timestamp")).toLongLong() / 1000;
    const int reads = discovery.contains(QStringLiteral("reads"))
        ? discovery.value(QStringLiteral("reads")).toInt()
        : -1;
    m_api->discover(m_playerId, m_key, m_currentId, current.value(QStringLiteral("secret")).toString(),
        discovery.value(QStringLiteral("uid")).toString(), reads, scanTime);
}

void SyncService::discoveryFinished(const QVariantMap& reply, const QString& playerId,
    const QString& creatureId)
{
    if (m_phase != Discoveries || playerId != m_playerId || creatureId != m_currentId
        || m_index >= m_pending.size()) {
        return;
    }
    if (!reply.value(QStringLiteral("team_joined")).toString().isEmpty()) {
        const QVariantMap current = creature(m_currentId);
        if (!current.isEmpty()) {
            m_player->joinedTeam(current);
        }
        ++m_reported;
        ++m_index;
        next();
        return;
    }
    const bool alreadyCounted = reply.value(QStringLiteral("alreadyCounted")).toBool();
    const bool counted = alreadyCounted || reply.value(QStringLiteral("discovered")).toBool();
    const QString status = alreadyCounted
        ? QStringLiteral("merged")
        : (counted ? QStringLiteral("counted") : QStringLiteral("rejected"));
    const QVariantMap saved = m_journal->markDiscovery(
        m_currentId, reply.value(QStringLiteral("event_id")).toString(), status);
    if (saved.value(QStringLiteral("ok")).toBool()) {
        emit creatureChanged(saved.value(QStringLiteral("result")).toMap());
        if (counted) {
            ++m_reported;
            if (!alreadyCounted) {
                const QVariantMap serverCreature = reply.value(QStringLiteral("creature")).toMap();
                const QVariantList refs = serverCreature.value(QStringLiteral("collections")).toList();
                if (serverCreature.contains(QStringLiteral("collections"))) {
                    const QVariantMap collectionsSaved = m_journal->setCollections(m_currentId, refs);
                    if (collectionsSaved.value(QStringLiteral("ok")).toBool()) {
                        emit creatureChanged(collectionsSaved.value(QStringLiteral("result")).toMap());
                    }
                }
                m_player->noteCollections(refs);
            }
        } else {
            ++m_failed;
        }
    } else {
        ++m_failed;
    }
    ++m_index;
    next();
}

void SyncService::setFavourite(const QString& creatureId, bool favourite)
{
    const QVariantMap current = creature(creatureId);
    if (current.isEmpty()) {
        emit favouriteSyncFailed(QStringLiteral("Creature not found"));
        return;
    }
    const QVariantMap saved = m_journal->setFavourite(creatureId, favourite, true);
    if (!saved.value(QStringLiteral("ok")).toBool()) {
        emit favouriteSyncFailed(saved.value(QStringLiteral("error")).toString());
        return;
    }
    const QVariantMap updated = saved.value(QStringLiteral("result")).toMap();
    emit creatureChanged(updated);
    if (m_phase == Idle) {
        if (current.value(QStringLiteral("verified")).toBool() && syncWithCreaturedex()) {
            sendFavourite(updated);
        }
    } else {
        const int index = m_favourites.indexOf(creatureId);
        if (index < 0 || (m_phase == Favourites && index < m_favouriteIndex)) {
            m_favourites.append(creatureId);
        }
    }
}

bool SyncService::sendFavourite(const QVariantMap& creature)
{
    if (!m_currentFavouriteId.isEmpty() || !creature.value(QStringLiteral("verified")).toBool()) {
        return false;
    }
    QString playerId;
    QString key;
    if (!m_player->credentials(&playerId, &key)) {
        return false;
    }
    const QString id = creature.value(QStringLiteral("creature_id_hex")).toString();
    m_playerId = playerId;
    m_key = key;
    m_currentFavouriteId = id;
    m_currentFavouriteValue = creature.value(QStringLiteral("favourite")).toBool();
    m_favouriteRequestFromSync = m_phase == Favourites;
    m_api->setFavourite(playerId, key, id, m_currentFavouriteValue);
    return true;
}

void SyncService::nextFavourite()
{
    if (m_phase != Favourites || !m_currentFavouriteId.isEmpty()) {
        return;
    }
    if (!syncWithCreaturedex()) {
        refreshPlayer();
        return;
    }
    while (m_favouriteIndex < m_favourites.size()) {
        const QString id = m_favourites.at(m_favouriteIndex);
        const QVariantMap current = creature(id);
        if (current.isEmpty() || !current.value(QStringLiteral("favourite_pending")).toBool()
            || !current.value(QStringLiteral("verified")).toBool()) {
            ++m_favouriteIndex;
            continue;
        }
        if (sendFavourite(current)) {
            return;
        }
        ++m_favouriteIndex;
    }
    refreshPlayer();
}

void SyncService::favouriteChanged(const QString& creatureId, const QVariantMap& reply,
    const QString& playerId)
{
    Q_UNUSED(reply);
    if (creatureId != m_currentFavouriteId || playerId != m_playerId) {
        return;
    }
    const bool fromSync = m_favouriteRequestFromSync;
    m_favouriteRequestFromSync = false;
    const QVariantMap current = creature(creatureId);
    bool retry = false;
    bool saveFailed = false;
    if (!current.isEmpty()) {
        if (current.value(QStringLiteral("favourite")).toBool() == m_currentFavouriteValue) {
            const QVariantMap saved = m_journal->setFavourite(creatureId, m_currentFavouriteValue, false);
            if (saved.value(QStringLiteral("ok")).toBool()) {
                emit creatureChanged(saved.value(QStringLiteral("result")).toMap());
            } else {
                saveFailed = true;
                emit favouriteSyncFailed(saved.value(QStringLiteral("error")).toString());
            }
        } else if (current.value(QStringLiteral("favourite_pending")).toBool()) {
            retry = true;
        }
    }
    m_currentFavouriteId.clear();
    if (m_phase == Favourites && fromSync) {
        if (saveFailed) {
            refreshPlayer();
            return;
        }
        if (retry) {
            if (!m_favourites.contains(creatureId)) {
                m_favourites.append(creatureId);
            }
        } else {
            ++m_favouriteIndex;
        }
        nextFavourite();
    }
}

void SyncService::requestFailed(const QString& operation, const QVariantMap& error)
{
    const QString serverMessage = error.value(QStringLiteral("server_message")).toString();
    const QString message = serverMessage.isEmpty()
        ? error.value(QStringLiteral("message")).toString()
        : serverMessage;
    QString displayMessage = message;
    if (error.value(QStringLiteral("offline")).toBool() && message != QStringLiteral("TIMEOUT")) {
        displayMessage = QStringLiteral("NO_CONNECTION: ") + message;
    }
    const int status = error.value(QStringLiteral("status")).toInt();
    const QString playerId = error.value(QStringLiteral("player_id")).toString();
    const QString creatureId = error.value(QStringLiteral("creature_id")).toString();
    if (operation == QStringLiteral("discover") && m_phase == Discoveries && playerId == m_playerId
        && creatureId == m_currentId) {
        if (status == 403 || status == 404) {
            const QVariantMap saved = m_journal->markDiscovery(m_currentId,
                error.value(QStringLiteral("event_id")).toString(), QStringLiteral("rejected"));
            if (saved.value(QStringLiteral("ok")).toBool()) {
                emit creatureChanged(saved.value(QStringLiteral("result")).toMap());
            }
            ++m_failed;
            ++m_index;
            next();
        } else {
            fail(displayMessage);
        }
        return;
    }
    if (operation == QStringLiteral("setFavourite") && creatureId == m_currentFavouriteId
        && playerId == m_playerId) {
        const bool fromSync = m_favouriteRequestFromSync;
        m_favouriteRequestFromSync = false;
        m_currentFavouriteId.clear();
        emit favouriteSyncFailed(displayMessage);
        if (m_phase == Favourites && fromSync) {
            refreshPlayer();
        }
        return;
    }
    if (operation == QStringLiteral("getEvents") && m_phase == Events) {
        finish();
    }
}

void SyncService::refreshPlayer()
{
    if (m_phase != Favourites) {
        return;
    }
    if (!m_player->credentials(&m_playerId, &m_key)) {
        fail(QStringLiteral("No player registered"));
        return;
    }
    m_phase = Player;
    m_player->refresh();
}

void SyncService::playerInfoRefreshed(const QVariantMap& player)
{
    Q_UNUSED(player);
    if (m_phase == Player) {
        loadEvents();
    }
}

void SyncService::refreshFailed(const QString& message)
{
    if (m_phase == Player) {
        fail(message);
    }
}

void SyncService::loadEvents()
{
    if (m_phase != Player) {
        return;
    }
    m_phase = Events;
    m_api->getEvents();
}

void SyncService::eventsLoaded(const QVariantMap& events)
{
    Q_UNUSED(events);
    if (m_phase == Events) {
        finish();
    }
}

void SyncService::registrationFinished(const QVariantMap& player)
{
    Q_UNUSED(player);
    if (m_phase == Register) {
        startDiscoveries();
    }
}

void SyncService::registrationFailed(const QString& message)
{
    if (m_phase == Register) {
        fail(message);
    }
}

void SyncService::finish()
{
    if (m_phase == Idle) {
        return;
    }
    m_phase = Idle;
    m_singleDiscovery = false;
    m_singleCreatureId.clear();
    m_currentId.clear();
    m_currentFavouriteId.clear();
    m_favouriteRequestFromSync = false;
    emit syncFinished(m_reported, m_failed);
}

void SyncService::fail(const QString& message)
{
    if (m_phase == Idle) {
        return;
    }
    m_phase = Idle;
    m_singleDiscovery = false;
    m_singleCreatureId.clear();
    m_currentId.clear();
    m_currentFavouriteId.clear();
    m_favouriteRequestFromSync = false;
    emit syncFailed(message);
}
