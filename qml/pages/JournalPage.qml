import QtQuick 2.0
import Sailfish.Silica 1.0
import "../components" as Components

Page {
    id: page
    allowedOrientations: Orientation.All
    property var creatures: journalBridge.list()
    property var settings: journalBridge.settings()
    property bool previewOpen: false
    property int pendingScanAction: 0
    property var pendingScanCreature: ({})

    function reload() {
        creatures = journalBridge.list()
    }

    function existingCreature(id) {
        var entries = journalBridge.list()
        for (var i = 0; i < entries.length; ++i) {
            if (entries[i].creature_id_hex === id) {
                return true
            }
        }
        return false
    }

    function confirmScan(action, creature) {
        pendingScanAction = action
        pendingScanCreature = creature
        pageStack.push(scanConfirmation)
    }

    function joinTeam(creature) {
        if (settings.sync_with_creaturedex === false) {
            status.text = qsTr("Sync with Creaturedex is disabled")
            return
        }
        status.text = qsTr("Joining team %1 ...").arg(creature.name || creature.creature_id_hex)
        playerService.joinTeam(creature)
    }

    SilicaListView {
        id: list
        anchors.fill: parent
        model: page.creatures
        header: PageHeader {
            title: qsTr("Creature Journal")
        }
        delegate: BackgroundItem {
            id: delegate
            width: list.width
            height: card.height + Theme.paddingLarge * 2

            Components.CreatureCard {
                id: card
                anchors.centerIn: parent
                pixelSize: 3
                spriteData: modelData.sprite_data || ""
                typeName: modelData.type || "Default"
                creatureName: modelData.name || modelData.creature_id_hex
                traits: [modelData.trait1 || "", modelData.trait2 || "", modelData.trait3 || ""]
                cardId: modelData.verified
                    ? (modelData.event_id_hex || "") + "-" + modelData.creature_id_hex
                    : ""
                typeColor: modelData.type_color || "#d86830"
                textColor: modelData.text_color || "#ffffff"
                palette: modelData.palette || []
            }
            onClicked: pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: modelData })
        }
        VerticalScrollDecorator { }
        PullDownMenu {
            MenuItem {
                text: qsTr("Scan card")
                onClicked: nfcScanner.scan()
            }
            MenuItem {
                text: qsTr("Collections")
                onClicked: pageStack.push(Qt.resolvedUrl("CollectionsPage.qml"))
            }
            MenuItem {
                text: qsTr("Sync discoveries")
                onClicked: syncService.sync()
            }
            MenuItem {
                text: qsTr("Player")
                onClicked: pageStack.push(Qt.resolvedUrl("PlayerPage.qml"))
            }
            MenuItem {
                text: qsTr("More")
                onClicked: pageStack.push(Qt.resolvedUrl("MorePage.qml"))
            }
        }
    }

    Label {
        id: status
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        width: parent.width - 2 * Theme.horizontalPageMargin
        horizontalAlignment: Text.AlignHCenter
        color: Theme.secondaryHighlightColor
        visible: text.length > 0
        wrapMode: Text.WordWrap
    }

    Connections {
        target: nfcScanner
        onScanStarted: {
            previewOpen = false
            status.text = qsTr("Hold the card near the phone")
        }
        onScanFinished: function(creature) {
            status.text = ""
            if (!creature.verified && settings.scan_unverified !== true) {
                confirmScan(1, creature)
                return
            }
            if (existingCreature(creature.creature_id_hex) || settings.autosave === true) {
                nfcScanner.saveScannedCard()
                return
            }
            previewOpen = true
            pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: creature, preview: true })
        }
        onCardSaved: function(creature) {
            page.reload()
            status.text = qsTr("Card saved: %1").arg(creature.name || creature.creature_id_hex)
            if (settings.sync_with_creaturedex !== false) {
                syncService.sync()
            }
            pendingScanAction = 0
            if (previewOpen) {
                previewOpen = false
                pageStack.pop()
            }
        }
        onScanDiscarded: {
            previewOpen = false
            pendingScanAction = 0
        }
        onTeamCardScanned: function(creature) {
            if (!creature.verified && settings.scan_unverified !== true) {
                confirmScan(2, creature)
            } else {
                joinTeam(creature)
            }
        }
        onScanFailed: function(message) {
            status.text = message
        }
    }

    Connections {
        target: playerService
        onTeamJoined: function(card) {
            page.reload()
            status.text = qsTr("Team joined: %1").arg(card.name || card.creature_id_hex)
            pendingScanAction = 0
            pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: card })
        }
        onPlayerError: function(message) {
            status.text = message
        }
        onRegistrationFailed: function(message) {
            status.text = message
        }
    }

    Connections {
        target: syncService
        onSyncFinished: function(reported, failed) {
            page.reload()
            status.text = qsTr("Sync: %1 reported, %2 failed").arg(reported).arg(failed)
        }
        onSyncFailed: function(message) {
            status.text = message
        }
    }

    Connections {
        target: journalBridge
        onJournalChanged: {
            page.reload()
            page.settings = journalBridge.settings()
        }
        onSettingsChanged: function(settings) {
            page.settings = settings
        }
    }

    Component {
        id: scanConfirmation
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
                        acceptText: qsTr("Continue")
                    }
                    Label {
                        x: Theme.horizontalPageMargin
                        width: parent.width - 2 * Theme.horizontalPageMargin
                        text: page.pendingScanAction === 2
                            ? qsTr("This team card has an invalid signature. Join its team anyway?")
                            : qsTr("This card has an invalid signature. Save it anyway?")
                        wrapMode: Text.WordWrap
                    }
                }
            }
            onAccepted: {
                if (page.pendingScanAction === 2) {
                    page.joinTeam(page.pendingScanCreature)
                } else {
                    nfcScanner.saveScannedCard()
                }
                page.pendingScanAction = 0
            }
            onRejected: {
                if (page.pendingScanAction === 1) {
                    nfcScanner.discardScannedCard()
                }
                page.pendingScanAction = 0
            }
        }
    }
}
