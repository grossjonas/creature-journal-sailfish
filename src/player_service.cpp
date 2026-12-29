#include "player_service.h"

#include "api_client.h"
#include "journal_bridge.h"

#include <QDateTime>
#include <QStringList>

namespace {
QString playerIdHex(const QVariant& value, bool pad = false)
{
    if (!value.isValid() || value.isNull()) {
        return {};
    }
    QString id;
    switch (value.type()) {
    case QVariant::Int:
    case QVariant::UInt:
    case QVariant::LongLong:
    case QVariant::ULongLong:
    case QVariant::Double:
        id = QString::number(value.toULongLong(), 16);
        break;
    default:
        id = value.toString();
        break;
    }
    if (id.isEmpty()) {
        return {};
    }
    id = id.toUpper();
    if (pad) {
        while (id.length() < 6) {
            id.prepend(QLatin1Char('0'));
        }
    }
    return id;
}

bool numericId(const QVariant& value)
{
    switch (value.type()) {
    case QVariant::Int:
    case QVariant::UInt:
    case QVariant::LongLong:
    case QVariant::ULongLong:
    case QVariant::Double:
        return true;
    default:
        return false;
    }
}

QString cardId(const QVariantMap& card)
{
    const QString id = card.value(QStringLiteral("creature_id_hex")).toString();
    if (!id.isEmpty()) {
        return id.toUpper();
    }
    const QByteArray raw = QByteArray::fromBase64(card.value(QStringLiteral("card")).toString().toUtf8());
    if (raw.size() < 5) {
        return {};
    }
    const QString high = QString::number(static_cast<quint8>(raw.at(3)), 16).rightJustified(2, QLatin1Char('0'));
    const QString low = QString::number(static_cast<quint8>(raw.at(4)), 16).rightJustified(2, QLatin1Char('0'));
    return (high + low).toUpper();
}
}

PlayerService::PlayerService(JournalBridge* journal, ApiClient* api, QObject* parent)
    : QObject(parent), m_journal(journal), m_api(api), m_registering(false), m_refreshing(false),
      m_renaming(false), m_linking(false), m_joiningTeam(false)
{
    connect(m_api, &ApiClient::challengeLoaded, this, &PlayerService::challengeFinished);
    connect(m_api, &ApiClient::playerRegistered, this, &PlayerService::playerRegistered);
    connect(m_api, &ApiClient::playerInfoLoaded, this, &PlayerService::playerInfoLoaded);
    connect(m_api, &ApiClient::usernameRenamed, this, &PlayerService::usernameRenamed);
    connect(m_api, &ApiClient::journalLinked, this, &PlayerService::journalLinked);
    connect(m_api, &ApiClient::teamDiscoveryFinished, this, &PlayerService::teamDiscoveryFinished);
    connect(m_api, &ApiClient::requestFailedDetailed, this, &PlayerService::apiRequestFailed);
    connect(m_journal, &JournalBridge::journalChanged, this, [this]() {
        emit playerChanged(player());
        emit collectionsChanged(m_journal->collections());
    });
}

QVariantMap PlayerService::publicPlayer(QVariantMap player) const
{
    player.remove(QStringLiteral("key"));
    return player;
}

QVariantMap PlayerService::player() const
{
    QVariantMap result = publicPlayer(m_journal->player());
    QString playerId;
    QString key;
    if (credentials(&playerId, &key)) {
        result.insert(QStringLiteral("player_id"), playerId);
    }
    if (!result.contains(QStringLiteral("event_id")) && result.contains(QStringLiteral("event"))) {
        result.insert(QStringLiteral("event_id"), result.value(QStringLiteral("event")).toString().toUpper());
    }
    if (!result.contains(QStringLiteral("team_name")) && result.contains(QStringLiteral("team"))) {
        result.insert(QStringLiteral("team_name"), result.value(QStringLiteral("team")));
    }
    if (result.contains(QStringLiteral("team_card"))) {
        const QVariantMap details = m_journal->creatureDetails(result.value(QStringLiteral("team_card")).toMap());
        if (details.value(QStringLiteral("ok")).toBool()) {
            result.insert(QStringLiteral("team_card"), details.value(QStringLiteral("result")));
        }
    }
    return result;
}

bool PlayerService::credentials(QString* playerId, QString* key) const
{
    const QVariantMap current = m_journal->player();
    QVariant id = current.value(QStringLiteral("player_id"));
    if (!id.isValid() || id.toString().isEmpty()) {
        id = current.value(QStringLiteral("id"));
    }
    *playerId = playerIdHex(id, numericId(id));
    *key = current.value(QStringLiteral("key")).toString();
    return !playerId->isEmpty() && !key->isEmpty();
}

bool PlayerService::savePlayer(const QVariantMap& fields)
{
    const QVariantMap saved = m_journal->updatePlayer(fields);
    if (!saved.value(QStringLiteral("ok")).toBool()) {
        emit playerError(saved.value(QStringLiteral("error")).toString());
        return false;
    }
    emit playerChanged(player());
    return true;
}

void PlayerService::registerPlayer()
{
    if (m_registering) {
        return;
    }
    QString playerId;
    QString key;
    if (credentials(&playerId, &key)) {
        emit playerChanged(player());
        if (!m_pendingTeamCard.isEmpty()) {
            const QVariantMap card = m_pendingTeamCard;
            m_pendingTeamCard.clear();
            joinTeam(card);
        }
        return;
    }
    m_registering = true;
    m_api->getChallenge();
}

void PlayerService::challengeFinished(const QVariantMap& challenge)
{
    if (!m_registering) {
        return;
    }
    const QVariantMap solved = m_journal->solveAltcha(challenge);
    if (!solved.value(QStringLiteral("ok")).toBool()) {
        m_registering = false;
        emit registrationFailed(solved.value(QStringLiteral("error")).toString());
        return;
    }
    m_api->newPlayer(solved.value(QStringLiteral("result")).toString());
}

void PlayerService::playerRegistered(const QVariantMap& reply)
{
    if (!m_registering) {
        return;
    }
    m_registering = false;
    const QString playerId = playerIdHex(reply.value(QStringLiteral("player_id")), true);
    const QString key = reply.value(QStringLiteral("key")).toString();
    if (playerId.isEmpty() || key.isEmpty()) {
        emit registrationFailed(QStringLiteral("Registration failed"));
        return;
    }
    QVariantMap fields;
    fields.insert(QStringLiteral("player_id"), playerId);
    fields.insert(QStringLiteral("key"), key);
    fields.insert(QStringLiteral("registered_at"), QDateTime::currentMSecsSinceEpoch());
    QVariant username = reply.value(QStringLiteral("username"));
    if (!username.isValid() || username.isNull()) {
        fields.insert(QStringLiteral("username"), QVariant());
    } else {
        fields.insert(QStringLiteral("username"), username);
    }
    QVariant eventId = reply.value(QStringLiteral("event_id"));
    if (!eventId.isValid() || eventId.isNull()) {
        fields.insert(QStringLiteral("event_id"), QVariant());
    } else {
        fields.insert(QStringLiteral("event_id"), eventId.toString().toUpper());
    }
    if (!savePlayer(fields)) {
        emit registrationFailed(QStringLiteral("Could not save player"));
        return;
    }
    const QVariantMap publicMap = player();
    emit registrationFinished(publicMap);
    linkLegacyJournal();
    if (!m_pendingTeamCard.isEmpty()) {
        const QVariantMap card = m_pendingTeamCard;
        m_pendingTeamCard.clear();
        joinTeam(card);
    }
}

void PlayerService::refresh()
{
    if (m_refreshing) {
        return;
    }
    QString playerId;
    QString key;
    if (!credentials(&playerId, &key)) {
        emit refreshFailed(QStringLiteral("No player registered"));
        return;
    }
    m_refreshing = true;
    m_api->getPlayer(playerId, key);
}

void PlayerService::playerInfoLoaded(const QVariantMap& info, const QString& playerId)
{
    QString currentId;
    QString key;
    if (!m_refreshing || !credentials(&currentId, &key) || currentId != playerId) {
        return;
    }
    m_refreshing = false;
    const QVariantMap current = m_journal->player();
    QVariantMap fields;
    const QStringList fieldsToUpdate = QStringList()
        << QStringLiteral("username") << QStringLiteral("event_id") << QStringLiteral("team_name")
        << QStringLiteral("team_id");
    for (const QString& field : fieldsToUpdate) {
        QVariant value = info.value(field);
        if (!value.isValid() || value.isNull()) {
            fields.insert(field, QVariant());
            continue;
        }
        if (field == QStringLiteral("event_id") || field == QStringLiteral("team_id")) {
            value = value.toString().toUpper();
        }
        fields.insert(field, value);
    }
    const QVariantMap teamCard = current.value(QStringLiteral("team_card")).toMap();
    const QString storedTeamId = cardId(teamCard);
    const QVariant serverTeam = info.value(QStringLiteral("team_id"));
    const bool serverHasTeam = serverTeam.isValid() && !serverTeam.isNull();
    const QString serverTeamId = serverTeam.toString().toUpper();
    const bool cardHasId = !teamCard.isEmpty() && !storedTeamId.isEmpty();
    if (current.contains(QStringLiteral("team_card"))
        && (cardHasId != serverHasTeam || (cardHasId && serverHasTeam && storedTeamId != serverTeamId))) {
        fields.insert(QStringLiteral("team_card"), QVariant());
    }
    if (!savePlayer(fields)) {
        emit refreshFailed(QStringLiteral("Could not save player profile"));
        return;
    }
    if (!noteCollections(info.value(QStringLiteral("collections")).toList())) {
        emit refreshFailed(QStringLiteral("Could not save collections"));
        return;
    }
    emit playerInfoRefreshed(player());
}

void PlayerService::rename(const QString& username)
{
    if (m_renaming) {
        return;
    }
    QString playerId;
    QString key;
    if (!credentials(&playerId, &key)) {
        emit playerError(QStringLiteral("No player registered"));
        return;
    }
    m_renaming = true;
    m_api->rename(playerId, key, username);
}

void PlayerService::usernameRenamed(const QString& username, const QString& playerId)
{
    QString currentId;
    QString key;
    if (!m_renaming || !credentials(&currentId, &key) || currentId != playerId) {
        return;
    }
    m_renaming = false;
    QVariantMap fields;
    fields.insert(QStringLiteral("username"), username);
    if (savePlayer(fields)) {
        emit usernameChanged(username);
    }
}

void PlayerService::linkLegacyJournal()
{
    if (m_linking) {
        return;
    }
    QString playerId;
    QString key;
    if (!credentials(&playerId, &key)) {
        return;
    }
    const QVariantMap current = m_journal->player();
    const QString journalId = current.value(QStringLiteral("journal_id")).toString();
    if (journalId.isEmpty() || current.value(QStringLiteral("journal_linked")).toBool()) {
        return;
    }
    m_linking = true;
    m_api->linkJournal(playerId, key, journalId);
}

void PlayerService::journalLinked(const QVariantMap& reply, const QString& playerId)
{
    QString currentId;
    QString key;
    if (!m_linking || !credentials(&currentId, &key) || currentId != playerId) {
        return;
    }
    m_linking = false;
    QVariantMap fields;
    fields.insert(QStringLiteral("journal_linked"), true);
    if (savePlayer(fields)) {
        emit journalLinkFinished(reply);
    }
}

void PlayerService::joinTeam(const QVariantMap& card)
{
    if (m_joiningTeam) {
        return;
    }
    QString playerId;
    QString key;
    if (!credentials(&playerId, &key)) {
        m_pendingTeamCard = card;
        registerPlayer();
        return;
    }
    const QString creatureId = cardId(card);
    const QString secret = card.value(QStringLiteral("secret")).toString();
    if (creatureId.isEmpty()) {
        emit playerError(QStringLiteral("Invalid team card"));
        return;
    }
    m_joiningTeam = true;
    m_teamCard = card;
    const QString uid = card.value(QStringLiteral("tag_uid")).toString();
    const int reads = card.contains(QStringLiteral("tag_reads"))
        ? card.value(QStringLiteral("tag_reads")).toInt()
        : -1;
    m_api->discoverTeam(playerId, key, creatureId, secret, uid, reads);
}

void PlayerService::teamDiscoveryFinished(const QVariantMap& reply, const QString& playerId,
    const QString& creatureId)
{
    QString currentId;
    QString key;
    if (!m_joiningTeam || !credentials(&currentId, &key) || currentId != playerId
        || cardId(m_teamCard) != creatureId) {
        return;
    }
    m_joiningTeam = false;
    if (reply.value(QStringLiteral("team_joined")).toString().isEmpty()) {
        const QString message = reply.value(QStringLiteral("error")).toString();
        emit playerError(message.isEmpty() ? QStringLiteral("Team join failed") : message);
        return;
    }
    joinedTeam(m_teamCard);
    refresh();
}

void PlayerService::joinedTeam(const QVariantMap& card)
{
    QVariantMap storedCard = card;
    storedCard.remove(QStringLiteral("tag_uid"));
    storedCard.remove(QStringLiteral("tag_reads"));
    const QVariantMap saved = m_journal->joinTeam(storedCard);
    if (!saved.value(QStringLiteral("ok")).toBool()) {
        emit playerError(saved.value(QStringLiteral("error")).toString());
        return;
    }
    emit teamJoined(saved.value(QStringLiteral("result")).toMap());
    emit playerChanged(player());
}

bool PlayerService::noteCollections(const QVariantList& refs)
{
    if (refs.isEmpty()) {
        return true;
    }
    const QVariantMap saved = m_journal->updateCollections(refs);
    if (!saved.value(QStringLiteral("ok")).toBool()) {
        emit playerError(saved.value(QStringLiteral("error")).toString());
        return false;
    }
    emit collectionsChanged(m_journal->collections());
    return true;
}

void PlayerService::apiRequestFailed(const QString& operation, const QVariantMap& error)
{
    const QString serverMessage = error.value(QStringLiteral("server_message")).toString();
    const QString message = serverMessage.isEmpty()
        ? error.value(QStringLiteral("message")).toString()
        : serverMessage;
    const QString playerId = error.value(QStringLiteral("player_id")).toString();
    const QString creatureId = error.value(QStringLiteral("creature_id")).toString();
    QString currentId;
    QString key;
    const bool haveCredentials = credentials(&currentId, &key);
    if ((operation == QStringLiteral("getChallenge") || operation == QStringLiteral("newPlayer"))
        && m_registering) {
        m_registering = false;
        emit registrationFailed(message);
        return;
    }
    if (operation == QStringLiteral("getPlayer") && m_refreshing && haveCredentials && currentId == playerId) {
        m_refreshing = false;
        emit playerError(message);
        emit refreshFailed(message);
        return;
    }
    if (operation == QStringLiteral("rename") && m_renaming && haveCredentials && currentId == playerId) {
        m_renaming = false;
        emit playerError(message);
        return;
    }
    if (operation == QStringLiteral("linkJournal") && m_linking && haveCredentials && currentId == playerId) {
        m_linking = false;
        emit playerError(message);
        return;
    }
    if (operation == QStringLiteral("discoverTeam") && m_joiningTeam && haveCredentials
        && currentId == playerId && cardId(m_teamCard) == creatureId) {
        m_joiningTeam = false;
        emit playerError(message);
    }
}
