#ifndef NFCSCANNER_H
#define NFCSCANNER_H

#include <QObject>
#include <QByteArray>
#include <QProcess>
#include <QString>
#include <QVariantMap>

class JournalBridge;

class NfcScanner : public QObject
{
    Q_OBJECT
public:
    explicit NfcScanner(JournalBridge* journal, QObject* parent = nullptr);

    Q_INVOKABLE void scan();
    Q_INVOKABLE void saveScannedCard();
    Q_INVOKABLE void discardScannedCard();

signals:
    void scanStarted();
    void scanFinished(const QVariantMap& creature);
    void cardSaved(const QVariantMap& creature);
    void scanDiscarded();
    void teamCardScanned(const QVariantMap& creature);
    void scanFailed(const QString& message);

private slots:
    void processFinished(int exitCode, QProcess::ExitStatus exitStatus);

private:
    JournalBridge* m_journal;
    QProcess* m_process;
    QString m_tempFile;
    QByteArray m_pendingCard;
};

#endif
