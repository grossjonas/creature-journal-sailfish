import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Share 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property var creature: ({})
    property bool preview: false
    property bool shareRequested: false
    property string statusText: ""

    function creatureUrl() {
        return "https://creaturecards.de/creatures/" + creature.creature_id_hex
    }

    function requestShare() {
        if (preview || !creature.verified || shareRequested) {
            return
        }
        shareRequested = true
        statusText = qsTr("Loading card ...")
        apiClient.getCardPng(creature.creature_id_hex)
    }

    function sharePng(path) {
        shareRequested = false
        statusText = ""
        pngShareAction.resources = [path]
        pngShareAction.trigger()
    }

    function shareLink() {
        shareRequested = false
        statusText = ""
        var url = creatureUrl()
        linkShareAction.resources = [{
            "data": url,
            "type": "text/x-url",
            "linkTitle": creature.name || url
        }]
        linkShareAction.trigger()
    }

    function eventLabel(eventId) {
        if (!eventId) {
            return ""
        }
        var event = eventCache.get(eventId)
        if (!event) {
            return eventId
        }
        if (event.is_fallback) {
            return ""
        }
        return event.label || event.name || event.event_id
    }

    function foundLabel(discovery) {
        var label = eventLabel(discovery.event_id)
        return label.length > 0 ? qsTr("Found: %1").arg(label) : qsTr("Found")
    }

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
                text: creature.note || qsTr("Note")
                visible: !page.preview
                color: creature.note ? Theme.primaryColor : Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
            Repeater {
                model: creature.found || []
                delegate: Column {
                    x: Theme.horizontalPageMargin
                    width: page.width - 2 * Theme.horizontalPageMargin
                    spacing: Theme.paddingSmall

                    Label {
                        width: parent.width
                        text: page.foundLabel(modelData)
                        color: Theme.secondaryHighlightColor
                        wrapMode: Text.WordWrap
                    }
                    Label {
                        width: parent.width
                        text: modelData.timestamp ? Qt.formatDateTime(new Date(modelData.timestamp), "dd.MM.yyyy hh:mm") : ""
                        visible: text.length > 0
                        color: Theme.secondaryColor
                        font.pixelSize: Theme.fontSizeSmall
                    }
                }
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !page.preview
                text: qsTr("Edit note")
                onClicked: pageStack.push(noteEditorDialog, { initialNote: creature.note || "" })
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
                visible: !page.preview && creature.verified
                text: qsTr("Share creature")
                onClicked: page.requestShare()
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !page.preview
                text: qsTr("Delete creature")
                onClicked: {
                    var returnPage = pageStack.previousPage
                    pageStack.push(deleteConfirmationDialog, {
                        creatureToDelete: page.creature,
                        returnPage: returnPage
                    })
                }
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: creature.verified
                text: qsTr("Load card PNG")
                onClicked: {
                    page.shareRequested = false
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

    ShareAction {
        id: pngShareAction
        title: qsTr("Share creature")
        mimeType: "image/png"
    }

    ShareAction {
        id: linkShareAction
        title: qsTr("Share creature link")
        mimeType: "text/x-url"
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
            if (creatureId !== page.creature.creature_id_hex) {
                return
            }
            if (page.shareRequested) {
                var saved = journalBridge.saveCardPng(creatureId, data)
                if (saved.ok) {
                    page.sharePng(saved.path)
                } else {
                    page.shareLink()
                }
            } else {
                page.statusText = qsTr("Card PNG loaded")
            }
        }
        onRequestFailedFor: function(operation, message, status, playerId, creatureId) {
            if (operation === "getCardPng" && creatureId === page.creature.creature_id_hex) {
                if (page.shareRequested) {
                    page.shareLink()
                } else {
                    page.statusText = message
                }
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

    Component {
        id: noteEditorDialog
        Dialog {
            id: noteDialog
            property string initialNote: ""
            allowedOrientations: Orientation.All

            SilicaFlickable {
                anchors.fill: parent
                contentHeight: noteColumn.height

                Column {
                    id: noteColumn
                    width: parent.width
                    spacing: Theme.paddingLarge

                    DialogHeader {
                        dialog: noteDialog
                        title: qsTr("Edit note")
                        cancelText: qsTr("Cancel")
                        acceptText: qsTr("Save")
                    }
                    TextArea {
                        id: noteEditor
                        x: Theme.horizontalPageMargin
                        width: parent.width - 2 * Theme.horizontalPageMargin
                        height: Theme.itemSizeExtraLarge * 4
                        label: qsTr("Note")
                        text: noteDialog.initialNote
                        wrapMode: Text.WordWrap
                        onTextChanged: {
                            if (text.length > 512) {
                                text = text.substring(0, 512)
                            }
                        }
                    }
                }
            }

            onAccepted: {
                var response = journalBridge.setNote(page.creature.creature_id_hex,
                    noteEditor.text.trim())
                if (response.ok) {
                    page.creature = response.result
                    page.statusText = qsTr("Note saved")
                } else {
                    page.statusText = response.error
                }
            }
        }
    }

    Component {
        id: deleteConfirmationDialog
        Dialog {
            id: deleteDialog
            property var creatureToDelete: ({})
            property var returnPage: null
            acceptDestination: returnPage
            acceptDestinationAction: PageStackAction.Pop
            allowedOrientations: Orientation.All

            SilicaFlickable {
                anchors.fill: parent
                contentHeight: deleteColumn.height

                Column {
                    id: deleteColumn
                    width: parent.width
                    spacing: Theme.paddingLarge

                    DialogHeader {
                        dialog: deleteDialog
                        title: qsTr("Confirm delete")
                        cancelText: qsTr("Cancel")
                        acceptText: qsTr("Delete")
                    }
                    Label {
                        x: Theme.horizontalPageMargin
                        width: parent.width - 2 * Theme.horizontalPageMargin
                        text: qsTr("Are you sure you want to delete this creature?")
                        wrapMode: Text.WordWrap
                    }
                }
            }

            onAccepted: {
                if (!journalBridge.remove(creatureToDelete.creature_id_hex)) {
                    page.statusText = qsTr("Could not delete creature")
                }
            }
        }
    }
}
