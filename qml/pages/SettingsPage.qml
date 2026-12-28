import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Pickers 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property var settings: journalBridge.settings()
    property string statusText: ""
    property string pendingImportPath: ""
    property bool ready: false

    function updateSetting(key, value) {
        if (!ready || settings[key] === value) {
            return
        }
        var fields = {}
        fields[key] = value
        var response = journalBridge.updateSettings(fields)
        if (response.ok) {
            settings = response.result
            statusText = ""
        } else {
            statusText = response.error || qsTr("Could not save setting")
        }
    }

    function exportJournal(path) {
        if (!path) {
            return
        }
        var response = journalBridge.exportJournal(path)
        if (response.ok) {
            statusText = qsTr("Backup saved: %1").arg(response.path)
        } else {
            statusText = response.error || qsTr("Export failed")
        }
    }

    function importJournal(path) {
        var response = journalBridge.importJournal(path)
        if (response.ok) {
            settings = journalBridge.settings()
            statusText = qsTr("%1 creatures imported").arg(response.result.count)
        } else {
            statusText = response.error || qsTr("Import failed")
        }
    }

    Component.onCompleted: ready = true

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: qsTr("Settings")
            }

            SectionHeader {
                text: qsTr("Scan")
            }
            TextSwitch {
                width: parent.width
                text: qsTr("Autosave scanned cards")
                checked: page.settings.autosave === true
                onCheckedChanged: page.updateSetting("autosave", checked)
            }
            TextSwitch {
                width: parent.width
                text: qsTr("Allow cards with invalid signature")
                checked: page.settings.scan_unverified === true
                onCheckedChanged: page.updateSetting("scan_unverified", checked)
            }

            SectionHeader {
                text: qsTr("Synchronization")
            }
            TextSwitch {
                width: parent.width
                text: qsTr("Sync with Creaturedex")
                checked: page.settings.sync_with_creaturedex !== false
                onCheckedChanged: page.updateSetting("sync_with_creaturedex", checked)
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Sync now")
                onClicked: {
                    page.statusText = ""
                    syncService.sync()
                }
            }

            SectionHeader {
                text: qsTr("Journal backup")
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: qsTr("The backup contains your journal and player account data.")
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Export journal")
                onClicked: pageStack.push(folderPicker)
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Import journal")
                onClicked: pageStack.push(filePicker)
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Show onboarding again")
                onClicked: pageStack.push(Qt.resolvedUrl("OnboardingPage.qml"))
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: page.statusText
                visible: text.length > 0
                color: Theme.secondaryHighlightColor
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
            }
        }
    }

    Component {
        id: folderPicker
        FolderPickerDialog {
            title: qsTr("Export journal")
            onAccepted: page.exportJournal(selectedPath)
        }
    }

    Component {
        id: filePicker
        FilePickerPage {
            title: qsTr("Import journal")
            onSelectedContentPropertiesChanged: {
                if (selectedContentProperties && selectedContentProperties.filePath) {
                    page.pendingImportPath = selectedContentProperties.filePath
                    pageStack.push(confirmImport)
                }
            }
        }
    }

    Component {
        id: confirmImport
        Dialog {
            allowedOrientations: Orientation.All
            SilicaFlickable {
                anchors.fill: parent
                contentHeight: column.height
                Column {
                    id: column
                    width: parent.width
                    DialogHeader {
                        cancelText: qsTr("Cancel")
                        acceptText: qsTr("Import")
                    }
                    Label {
                        x: Theme.horizontalPageMargin
                        width: parent.width - 2 * Theme.horizontalPageMargin
                        text: qsTr("Import replaces the current journal, player and settings. Continue?")
                        wrapMode: Text.WordWrap
                    }
                }
            }
            onAccepted: page.importJournal(page.pendingImportPath)
        }
    }

    Connections {
        target: syncService
        onSyncFinished: function(reported, failed) {
            page.statusText = qsTr("Sync: %1 reported, %2 failed").arg(reported).arg(failed)
        }
        onSyncFailed: function(message) {
            page.statusText = message
        }
    }

    Connections {
        target: journalBridge
        onJournalChanged: page.settings = journalBridge.settings()
        onSettingsChanged: function(settings) {
            page.settings = settings
        }
    }
}
