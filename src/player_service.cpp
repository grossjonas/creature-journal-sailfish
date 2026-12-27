#include "player_service.h"

#include "api_client.h"
#include "journal_bridge.h"

#include <QDateTime>

PlayerService::PlayerService(JournalBridge* journal, ApiClient* api, QObject* parent)
    : QObject(parent), m_journal(journal), m_api(api), m_registering(false)
{
    connect(m_api, &ApiClient::challengeLoaded, this, &PlayerService::challengeFinished);
    connect(m_api, &ApiClient::playerRegistered, this, &PlayerService::playerRegistered);
    connect(m_api, &ApiClient::requestFailed, this, &PlayerService::apiRequestFailed);
}

QVariantMap PlayerService::publicPlayer(QVariantMap player) const
{
    player.remove(QStringLiteral("key"));
    return player;
}

QVariantMap PlayerService::player() const
{
    return publicPlayer(m_journal->player());
}

void PlayerService::registerPlayer()
{
    if (m_registering) {
        return;
    }
    const QVariantMap current = m_journal->player();
    if (!current.value(QStringLiteral("player_id")).toString().isEmpty()
        && !current.value(QStringLiteral("key")).toString().isEmpty()) {
        emit playerChanged(publicPlayer(current));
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
    QString playerId = reply.value(QStringLiteral("player_id")).toString().toUpper();
    const QString key = reply.value(QStringLiteral("key")).toString();
    if (playerId.isEmpty() || key.isEmpty()) {
        emit registrationFailed(QStringLiteral("Registration failed"));
        return;
    }
    while (playerId.length() < 6) {
        playerId.prepend(QLatin1Char('0'));
    }
    QVariantMap fields;
    fields.insert(QStringLiteral("player_id"), playerId);
    fields.insert(QStringLiteral("key"), key);
    fields.insert(QStringLiteral("registered_at"), QDateTime::currentMSecsSinceEpoch());
    if (reply.contains(QStringLiteral("username"))
        && !reply.value(QStringLiteral("username")).toString().isEmpty()) {
        fields.insert(QStringLiteral("username"), reply.value(QStringLiteral("username")));
    }
    if (reply.contains(QStringLiteral("event_id"))
        && !reply.value(QStringLiteral("event_id")).toString().isEmpty()) {
        fields.insert(QStringLiteral("event_id"), reply.value(QStringLiteral("event_id")).toString().toUpper());
    }
    const QVariantMap saved = m_journal->updatePlayer(fields);
    if (!saved.value(QStringLiteral("ok")).toBool()) {
        emit registrationFailed(saved.value(QStringLiteral("error")).toString());
        return;
    }
    const QVariantMap publicMap = publicPlayer(saved.value(QStringLiteral("result")).toMap());
    emit registrationFinished(publicMap);
    emit playerChanged(publicMap);
}

void PlayerService::apiRequestFailed(const QString& message)
{
    if (!m_registering) {
        return;
    }
    m_registering = false;
    emit registrationFailed(message);
}
