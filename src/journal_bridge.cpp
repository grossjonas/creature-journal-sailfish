#include "journal_bridge.h"

#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QRegularExpression>
#include <QSaveFile>
#include <QStandardPaths>

namespace {
QVariantMap failure(const QString& message)
{
    QVariantMap result;
    result.insert(QStringLiteral("ok"), false);
    result.insert(QStringLiteral("error"), message);
    return result;
}
}

JournalBridge::JournalBridge(QObject* parent)
    : QObject(parent)
{
    QString directory = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation);
    if (directory.isEmpty()) {
        directory = QDir::homePath();
    }
    QDir().mkpath(directory);
    m_journalPath = directory + QStringLiteral("/journal.json");
}

QVariantMap JournalBridge::parseResponse(char* response) const
{
    if (!response) {
        QVariantMap error;
        error.insert(QStringLiteral("ok"), false);
        error.insert(QStringLiteral("error"), QStringLiteral("No response"));
        return error;
    }
    const QByteArray json(response);
    cj_free_string(response);
    const QJsonDocument document = QJsonDocument::fromJson(json);
    if (!document.isObject()) {
        QVariantMap error;
        error.insert(QStringLiteral("ok"), false);
        error.insert(QStringLiteral("error"), QStringLiteral("Invalid response"));
        return error;
    }
    return document.object().toVariantMap();
}

QVariantList JournalBridge::list() const
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QVariantMap response = parseResponse(cj_journal_list(path.constData()));
    if (!response.value(QStringLiteral("ok")).toBool()) {
        return {};
    }
    return response.value(QStringLiteral("result")).toList();
}

QVariantMap JournalBridge::addCard(const QByteArray& data, const QString& uid, int reads)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray uidBytes = uid.toUtf8();
    const char* uidPointer = uid.isEmpty() ? nullptr : uidBytes.constData();
    return parseResponse(cj_journal_add_card(
        path.constData(),
        reinterpret_cast<const unsigned char*>(data.constData()),
        static_cast<size_t>(data.size()),
        uidPointer,
        reads));
}

bool JournalBridge::remove(const QString& id)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray idBytes = id.toUtf8();
    const QVariantMap response = parseResponse(cj_journal_remove(path.constData(), idBytes.constData()));
    const bool removed = response.value(QStringLiteral("ok")).toBool();
    if (removed) {
        emit journalChanged();
    }
    return removed;
}

QVariantMap JournalBridge::setNote(const QString& id, const QString& note)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray idBytes = id.toUtf8();
    const QByteArray noteBytes = note.toUtf8();
    QVariantMap response = parseResponse(cj_journal_set_note(
        path.constData(), idBytes.constData(), noteBytes.constData()));
    if (response.value(QStringLiteral("ok")).toBool()) {
        emit journalChanged();
    }
    return response;
}

QVariantMap JournalBridge::saveCardPng(const QString& id, const QByteArray& data)
{
    if (data.isEmpty()) {
        return failure(QStringLiteral("Card image is empty"));
    }
    QString directoryPath = QStandardPaths::writableLocation(QStandardPaths::PicturesLocation);
    if (directoryPath.isEmpty()) {
        directoryPath = QDir::homePath() + QStringLiteral("/Pictures");
    }
    if (!QDir().mkpath(directoryPath)) {
        return failure(QStringLiteral("Could not create picture directory"));
    }
    QString safeId = id;
    safeId.replace(QRegularExpression(QStringLiteral("[^A-Za-z0-9_-]")), QStringLiteral("_"));
    const QString fileName = QStringLiteral("creature-%1-card.png").arg(safeId);
    const QString filePath = QDir(directoryPath).filePath(fileName);
    QSaveFile file(filePath);
    if (!file.open(QIODevice::WriteOnly)) {
        return failure(file.errorString());
    }
    if (file.write(data) != data.size() || !file.commit()) {
        return failure(file.errorString());
    }
    QVariantMap result;
    result.insert(QStringLiteral("ok"), true);
    result.insert(QStringLiteral("path"), filePath);
    return result;
}

QVariantMap JournalBridge::cardFromNdef(const QByteArray& data)
{
    return parseResponse(cj_card_from_ndef(
        reinterpret_cast<const unsigned char*>(data.constData()),
        static_cast<size_t>(data.size())));
}

QVariantMap JournalBridge::creatureDetails(const QVariantMap& card) const
{
    const QByteArray json = QJsonDocument(QJsonObject::fromVariantMap(card)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_creature_detail(json.constData()));
}

QVariantMap JournalBridge::markDiscovery(const QString& id, const QString& eventId, const QString& status)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray idBytes = id.toUtf8();
    const QByteArray eventBytes = eventId.toUtf8();
    const QByteArray statusBytes = status.toUtf8();
    const char* eventPointer = eventId.isEmpty() ? nullptr : eventBytes.constData();
    return parseResponse(cj_journal_mark_discovery(
        path.constData(), idBytes.constData(), eventPointer, statusBytes.constData()));
}

QVariantMap JournalBridge::solveAltcha(const QVariantMap& challenge)
{
    const QByteArray json = QJsonDocument(QJsonObject::fromVariantMap(challenge)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_solve_altcha(json.constData()));
}

QVariantMap JournalBridge::updatePlayer(const QVariantMap& fields)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    QJsonObject object;
    for (auto it = fields.constBegin(); it != fields.constEnd(); ++it) {
        if (!it.value().isValid() || it.value().isNull()) {
            object.insert(it.key(), QJsonValue(QJsonValue::Null));
        } else {
            object.insert(it.key(), QJsonValue::fromVariant(it.value()));
        }
    }
    const QByteArray json = QJsonDocument(object).toJson(QJsonDocument::Compact);
    return parseResponse(cj_journal_update_player(path.constData(), json.constData()));
}

QVariantMap JournalBridge::updateCollections(const QVariantList& refs)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray json = QJsonDocument(QJsonArray::fromVariantList(refs)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_journal_update_collections(path.constData(), json.constData()));
}

QVariantMap JournalBridge::setFavourite(const QString& id, bool favourite, bool pending)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray idBytes = id.toUtf8();
    return parseResponse(cj_journal_set_favourite(
        path.constData(), idBytes.constData(), favourite ? 1 : 0, pending ? 1 : 0));
}

QVariantMap JournalBridge::setCollections(const QString& id, const QVariantList& refs)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray idBytes = id.toUtf8();
    const QByteArray json = QJsonDocument(QJsonArray::fromVariantList(refs)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_journal_set_collections(path.constData(), idBytes.constData(), json.constData()));
}

QVariantMap JournalBridge::joinTeam(const QVariantMap& card)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray json = QJsonDocument(QJsonObject::fromVariantMap(card)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_journal_join_team(path.constData(), json.constData()));
}

QVariantMap JournalBridge::updateSettings(const QVariantMap& fields)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    QJsonObject object;
    for (auto it = fields.constBegin(); it != fields.constEnd(); ++it) {
        if (!it.value().isValid() || it.value().isNull()) {
            object.insert(it.key(), QJsonValue(QJsonValue::Null));
        } else {
            object.insert(it.key(), QJsonValue::fromVariant(it.value()));
        }
    }
    const QByteArray json = QJsonDocument(object).toJson(QJsonDocument::Compact);
    const QVariantMap response = parseResponse(cj_journal_update_settings(path.constData(), json.constData()));
    if (response.value(QStringLiteral("ok")).toBool()) {
        emit settingsChanged(response.value(QStringLiteral("result")).toMap());
    }
    return response;
}

QVariantMap JournalBridge::exportJournal(const QString& directoryPath)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    QVariantMap response = parseResponse(cj_journal_export(path.constData()));
    if (!response.value(QStringLiteral("ok")).toBool()) {
        return response;
    }
    if (directoryPath.isEmpty()) {
        return failure(QStringLiteral("No export directory selected"));
    }
    QDir directory(directoryPath);
    if (!directory.exists()) {
        return failure(QStringLiteral("Export directory does not exist"));
    }
    const QString base = directory.filePath(QStringLiteral("creature_journal_")
        + QDateTime::currentDateTime().toString(QStringLiteral("yyyyMMdd_hhmm")));
    QString filePath = base + QStringLiteral(".journal");
    for (int suffix = 1; QFile::exists(filePath); ++suffix) {
        filePath = QStringLiteral("%1_%2.journal").arg(base).arg(suffix);
    }
    const QByteArray encoded = QJsonDocument(
        QJsonObject::fromVariantMap(response.value(QStringLiteral("result")).toMap()))
        .toJson(QJsonDocument::Compact);
    const QString temporaryPath = filePath + QStringLiteral(".new");
    QFile file(temporaryPath);
    if (!file.open(QIODevice::WriteOnly)) {
        return failure(file.errorString());
    }
    const qint64 written = file.write(encoded);
    file.close();
    if (written != encoded.size()) {
        QFile::remove(temporaryPath);
        return failure(QStringLiteral("Could not write backup"));
    }
    if (!QFile::rename(temporaryPath, filePath)) {
        QFile::remove(temporaryPath);
        return failure(QStringLiteral("Could not finalize backup"));
    }
    response.insert(QStringLiteral("path"), filePath);
    return response;
}

QVariantMap JournalBridge::importJournal(const QString& filePath)
{
    QFile file(filePath);
    if (!file.open(QIODevice::ReadOnly)) {
        return failure(file.errorString());
    }
    const QByteArray data = file.readAll();
    file.close();
    if (data.isEmpty()) {
        return failure(QStringLiteral("Backup is empty"));
    }
    const QByteArray path = QFile::encodeName(m_journalPath);
    QVariantMap response = parseResponse(cj_journal_import(path.constData(), data.constData()));
    if (response.value(QStringLiteral("ok")).toBool()) {
        emit journalChanged();
        emit settingsChanged(settings());
    }
    return response;
}

QVariantMap JournalBridge::readSection(const QString& section) const
{
    QFile file(m_journalPath);
    if (!file.open(QIODevice::ReadOnly)) {
        return {};
    }
    const QJsonDocument document = QJsonDocument::fromJson(file.readAll());
    if (!document.isObject()) {
        return {};
    }
    return document.object().value(section).toObject().toVariantMap();
}

QVariantMap JournalBridge::player() const
{
    return readSection(QStringLiteral("player"));
}

QVariantMap JournalBridge::settings() const
{
    return readSection(QStringLiteral("settings"));
}

QVariantList JournalBridge::collections() const
{
    QFile file(m_journalPath);
    if (!file.open(QIODevice::ReadOnly)) {
        return {};
    }
    const QJsonDocument document = QJsonDocument::fromJson(file.readAll());
    if (!document.isObject()) {
        return {};
    }
    return document.object().value(QStringLiteral("collections")).toArray().toVariantList();
}

QVariantMap JournalBridge::collectionCache() const
{
    const QByteArray cachePath = QFile::encodeName(
        QFileInfo(m_journalPath).dir().filePath(QStringLiteral("collections.json")));
    return parseResponse(cj_collection_cache_read(cachePath.constData()));
}

QVariantMap JournalBridge::storeCollection(const QVariantMap& apiResponse)
{
    const QByteArray cachePath = QFile::encodeName(
        QFileInfo(m_journalPath).dir().filePath(QStringLiteral("collections.json")));
    const QByteArray json = QJsonDocument(QJsonObject::fromVariantMap(apiResponse)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_collection_cache_fetch(cachePath.constData(), json.constData()));
}

QVariantList JournalBridge::inCollection(const QString& slug)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray slugBytes = slug.toUtf8();
    const QVariantMap response = parseResponse(cj_journal_in_collection(path.constData(), slugBytes.constData()));
    if (!response.value(QStringLiteral("ok")).toBool()) {
        return {};
    }
    return response.value(QStringLiteral("result")).toList();
}

QVariantList JournalBridge::collectionCards(const QString& slug, const QVariantList& downloaded)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray slugBytes = slug.toUtf8();
    const QByteArray json = QJsonDocument(QJsonArray::fromVariantList(downloaded)).toJson(QJsonDocument::Compact);
    const QVariantMap response = parseResponse(cj_journal_collection_cards(
        path.constData(), slugBytes.constData(), json.constData()));
    if (!response.value(QStringLiteral("ok")).toBool()) {
        return {};
    }
    return response.value(QStringLiteral("result")).toList();
}

QString JournalBridge::eventCachePath() const
{
    return QFileInfo(m_journalPath).dir().filePath(QStringLiteral("events.json"));
}

QVariantList JournalBridge::eventCacheEvents() const
{
    const QByteArray path = QFile::encodeName(eventCachePath());
    const QVariantMap response = parseResponse(cj_event_cache_list(path.constData()));
    if (!response.value(QStringLiteral("ok")).toBool()) {
        return {};
    }
    return response.value(QStringLiteral("result")).toList();
}

QVariantMap JournalBridge::eventCacheGet(const QString& eventId) const
{
    const QByteArray path = QFile::encodeName(eventCachePath());
    const QByteArray id = eventId.toUtf8();
    const QVariantMap response = parseResponse(cj_event_cache_get(path.constData(), id.constData()));
    if (!response.value(QStringLiteral("ok")).toBool()) {
        return {};
    }
    return response.value(QStringLiteral("result")).toMap();
}

QString JournalBridge::eventIdForFind(qint64 timestamp, const QString& eventId) const
{
    const QByteArray path = QFile::encodeName(eventCachePath());
    const QByteArray id = eventId.toUtf8();
    const QVariantMap response = parseResponse(cj_event_cache_event_id_for_find(
        path.constData(), static_cast<long long>(timestamp), id.isEmpty() ? nullptr : id.constData()));
    if (!response.value(QStringLiteral("ok")).toBool()) {
        return {};
    }
    return response.value(QStringLiteral("result")).toString();
}

QVariantMap JournalBridge::storeEvents(const QVariantMap& apiResponse)
{
    const QByteArray path = QFile::encodeName(eventCachePath());
    const QByteArray json = QJsonDocument(QJsonObject::fromVariantMap(apiResponse)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_event_cache_fetch(path.constData(), json.constData()));
}

QVariantMap JournalBridge::fillEvents()
{
    const QByteArray journalPath = QFile::encodeName(m_journalPath);
    const QByteArray eventsPath = QFile::encodeName(eventCachePath());
    const QVariantMap response = parseResponse(cj_event_cache_fill_journal(journalPath.constData(), eventsPath.constData()));
    if (response.value(QStringLiteral("ok")).toBool()
        && response.value(QStringLiteral("result")).toMap().value(QStringLiteral("named")).toInt() > 0) {
        emit journalChanged();
    }
    return response;
}

QVariantMap JournalBridge::noteCollection(const QVariantMap& collection)
{
    const QByteArray path = QFile::encodeName(m_journalPath);
    const QByteArray json = QJsonDocument(QJsonObject::fromVariantMap(collection)).toJson(QJsonDocument::Compact);
    return parseResponse(cj_journal_note_collection(path.constData(), json.constData()));
}
