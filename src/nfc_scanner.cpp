#include "nfc_scanner.h"

#include "journal_bridge.h"

#include <QDir>
#include <QFile>
#include <QStringList>
#include <QUuid>

NfcScanner::NfcScanner(JournalBridge* journal, QObject* parent)
    : QObject(parent), m_journal(journal), m_process(nullptr)
{
}

void NfcScanner::scan()
{
    m_pendingCard.clear();
    if (m_process && m_process->state() != QProcess::NotRunning) {
        return;
    }
    if (m_process) {
        m_process->deleteLater();
    }
    m_tempFile = QDir::tempPath() + QStringLiteral("/creature-journal-")
        + QUuid::createUuid().toString(QUuid::WithoutBraces) + QStringLiteral(".bin");
    m_process = new QProcess(this);
    connect(m_process, static_cast<void (QProcess::*)(int, QProcess::ExitStatus)>(&QProcess::finished),
        this, &NfcScanner::processFinished);
    connect(m_process, &QProcess::errorOccurred, this, [this](QProcess::ProcessError error) {
        m_pendingCard.clear();
        QFile::remove(m_tempFile);
        emit scanFailed(m_process->errorString());
        Q_UNUSED(error);
    });
    m_process->setProgram(QStringLiteral("ndef-read"));
    m_process->setArguments(QStringList() << m_tempFile);
    emit scanStarted();
    m_process->start();
}

void NfcScanner::saveScannedCard()
{
    if (m_pendingCard.isEmpty()) {
        emit scanFailed(QStringLiteral("No scanned card"));
        return;
    }
    const QVariantMap saved = m_journal->addCard(m_pendingCard);
    if (!saved.value(QStringLiteral("ok")).toBool()) {
        emit scanFailed(saved.value(QStringLiteral("error")).toString());
        return;
    }
    m_pendingCard.clear();
    emit cardSaved(saved.value(QStringLiteral("result")).toMap());
}

void NfcScanner::discardScannedCard()
{
    m_pendingCard.clear();
    emit scanDiscarded();
}

void NfcScanner::processFinished(int exitCode, QProcess::ExitStatus exitStatus)
{
    m_pendingCard.clear();
    QByteArray data;
    QFile file(m_tempFile);
    if (file.open(QIODevice::ReadOnly)) {
        data = file.readAll();
        file.close();
    }
    QFile::remove(m_tempFile);
    if (exitCode != 0 || exitStatus != QProcess::NormalExit || data.isEmpty()) {
        emit scanFailed(QStringLiteral("NFC scan failed"));
        return;
    }
    const QVariantMap parsed = m_journal->cardFromNdef(data);
    if (!parsed.value(QStringLiteral("ok")).toBool()) {
        emit scanFailed(parsed.value(QStringLiteral("error")).toString());
        return;
    }
    const QVariantMap result = parsed.value(QStringLiteral("result")).toMap();
    const QVariantMap creature = result.value(QStringLiteral("creature")).toMap();
    if (creature.value(QStringLiteral("is_team_card")).toBool()) {
        emit teamCardScanned(creature);
        return;
    }
    m_pendingCard = QByteArray::fromBase64(result.value(QStringLiteral("card")).toString().toUtf8());
    if (m_pendingCard.isEmpty()) {
        emit scanFailed(QStringLiteral("Scanned card is empty"));
        return;
    }
    emit scanFinished(creature);
}
