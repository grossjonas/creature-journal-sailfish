import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property var creature: ({})
    property bool preview: false
    property string statusText: ""

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: page.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: creature.name || qsTr("Creature")
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: creature.creature_id_hex + " · " + creature.type
                color: Theme.secondaryHighlightColor
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: qsTr("Traits: %1, %2, %3").arg(creature.trait1).arg(creature.trait2).arg(creature.trait3)
                wrapMode: Text.WordWrap
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: qsTr("Secret: %1").arg(creature.secret)
                wrapMode: Text.WordWrap
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: creature.note || ""
                visible: text.length > 0
                wrapMode: Text.WordWrap
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: page.preview
                text: qsTr("Save to journal")
                onClicked: {
                    page.statusText = qsTr("Saving ...")
                    nfcScanner.saveScannedCard()
                }
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: page.preview
                text: qsTr("Discard")
                onClicked: {
                    nfcScanner.discardScannedCard()
                    pageStack.pop()
                }
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !page.preview && !creature.is_team_card
                text: creature.favourite ? qsTr("Remove favourite") : qsTr("Add favourite")
                onClicked: {
                    page.statusText = ""
                    syncService.setFavourite(creature.creature_id_hex, !creature.favourite)
                }
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: creature.verified
                text: qsTr("Load card PNG")
                onClicked: {
                    page.statusText = ""
                    apiClient.getCardPng(creature.creature_id_hex)
                }
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                horizontalAlignment: Text.AlignHCenter
                text: page.statusText
                visible: text.length > 0
                color: Theme.secondaryHighlightColor
                wrapMode: Text.WordWrap
            }
        }
    }

    Connections {
        target: syncService
        onCreatureChanged: function(changed) {
            if (changed.creature_id_hex === page.creature.creature_id_hex) {
                page.creature = changed
            }
        }
        onFavouriteSyncFailed: function(message) {
            page.statusText = message
        }
    }

    Connections {
        target: apiClient
        onCardPngReady: function(creatureId, data) {
            if (creatureId === page.creature.creature_id_hex) {
                page.statusText = qsTr("Card PNG loaded")
            }
        }
        onRequestFailedFor: function(operation, message, status, playerId, creatureId) {
            if (operation === "getCardPng" && creatureId === page.creature.creature_id_hex) {
                page.statusText = message
            }
        }
    }

    Connections {
        target: nfcScanner
        onCardSaved: function(saved) {
            if (saved.creature_id_hex === page.creature.creature_id_hex) {
                page.creature = saved
                page.preview = false
                page.statusText = qsTr("Card saved")
            }
        }
        onScanFailed: function(message) {
            page.statusText = message
        }
    }
}
