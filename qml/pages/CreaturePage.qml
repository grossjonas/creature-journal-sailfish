import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Share 1.0
import "../components" as Components
import "../components/CreatureLinks.js" as CreatureLinks

Page {
    id: page
    allowedOrientations: Orientation.All
    property var creature: ({})
    property bool preview: false
    property bool replace: false
    property bool shareRequested: false
    property bool reportRequested: false
    property int cardPixelSize: 1
    property string statusText: ""

    function updateCardSize() {
        var available = Math.min(page.width - 2 * Theme.horizontalPageMargin, 350)
        cardPixelSize = Math.max(1, Math.floor(available / 42))
    }

    function requestSave() {
        if (preview && replace) {
            pageStack.push(replaceConfirmationDialog, { creatureToReplace: creature })
            return
        }
        statusText = qsTr("Saving ...")
        nfcScanner.saveScannedCard()
    }

    function pendingDiscovery() {
        var found = creature.found || []
        for (var i = 0; i < found.length; ++i) {
            if (found[i].sync === "pending") {
                return found[i]
            }
        }
        return null
    }

    function reportDiscovery() {
        if (preview || reportRequested) {
            return
        }
        if (!pendingDiscovery()) {
            statusText = qsTr("No pending discovery")
            return
        }
        reportRequested = true
        statusText = qsTr("Reporting discovery ...")
        syncService.reportDiscovery(creature.creature_id_hex)
    }

    function collectionProgress(collection) {
        var cached = collectionCache.get(collection.slug)
        var amount = collection.amount || cached.amount || 0
        return qsTr("%1 of %2 cards").arg(journalBridge.inCollection(collection.slug).length).arg(amount)
    }

    function openSecretLink() {
        var url = CreatureLinks.normalizedUrl(creature.secret)
        if (url.length > 0) {
            Qt.openUrlExternally(url)
        } else {
            statusText = qsTr("Could not open link")
        }
    }

    function openCreatureLink() {
        if (creature.verified) {
            Qt.openUrlExternally(creatureUrl())
        }
    }

    Component.onCompleted: updateCardSize()
    onWidthChanged: updateCardSize()
    backNavigation: !page.preview || page.replace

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
        if (!event || !event.event_id) {
            return eventId
        }
        if (event.is_fallback) {
            return ""
        }
        return event.label || event.name || event.event_id
    }

    function foundDiscoveries() {
        var found = creature.found || []
        var result = []
        for (var i = found.length - 1; i >= 0; --i) {
            if (found[i].sync === "counted") {
                result.push(found[i])
            }
        }
        if (result.length === 0) {
            var timestamp = page.preview ? Date.now() : 0
            if (!page.preview && found.length > 0) {
                timestamp = Number(found[found.length - 1].timestamp || 0)
            }
            if (timestamp > 0) {
                result.push({ timestamp: timestamp, sync: "counted", event_id: "" })
            }
        }
        return result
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
            Components.CreatureCard {
                anchors.horizontalCenter: parent.horizontalCenter
                pixelSize: page.cardPixelSize
                spriteData: creature.sprite_data || ""
                typeName: creature.type || "Default"
                typeIcon: creature.type_icon || "file-neutral"
                creatureName: creature.name || creature.creature_id_hex
                traits: [creature.trait1 || "", creature.trait2 || "", creature.trait3 || ""]
                cardId: creature.verified
                    ? (creature.event_id_hex || "") + "-" + creature.creature_id_hex
                    : ""
                typeColor: creature.type_color || "#d86830"
                textColor: creature.text_color || "#ffffff"
                palette: creature.palette || []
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
                model: page.foundDiscoveries()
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
                visible: !page.preview && page.pendingDiscovery() !== null
                text: page.reportRequested ? qsTr("Reporting ...") : qsTr("Report pending discovery")
                enabled: !page.reportRequested
                onClicked: page.reportDiscovery()
            }
            SectionHeader {
                text: qsTr("Collections")
                visible: !page.preview && (creature.collections || []).length > 0
            }
            Repeater {
                model: page.preview ? [] : (creature.collections || [])
                delegate: BackgroundItem {
                    x: Theme.horizontalPageMargin
                    width: page.width - 2 * Theme.horizontalPageMargin
                    height: Theme.itemSizeSmall
                    Label {
                        anchors.fill: parent
                        anchors.leftMargin: Theme.paddingLarge
                        anchors.rightMargin: Theme.paddingLarge
                        text: (modelData.name || modelData.slug) + " · " + page.collectionProgress(modelData)
                        color: Theme.primaryColor
                        verticalAlignment: Text.AlignVCenter
                        wrapMode: Text.WordWrap
                    }
                    onClicked: pageStack.push(Qt.resolvedUrl("CollectionDetailPage.qml"), { slug: modelData.slug })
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
                text: page.replace ? qsTr("Replace creature") : qsTr("Save to journal")
                onClicked: page.requestSave()
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: page.preview
                text: qsTr("Discard")
                onClicked: pageStack.push(discardConfirmationDialog, { returnPage: pageStack.previousPage })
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
                visible: !page.preview && creature.verified
                text: qsTr("View in Creaturedex")
                onClicked: page.openCreatureLink()
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !page.preview && CreatureLinks.normalizedUrl(creature.secret).length > 0
                text: CreatureLinks.isYouTube(creature.secret) ? qsTr("Open secret video") : qsTr("Open secret link")
                onClicked: page.openSecretLink()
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
        onSyncFinished: function(reported, failed) {
            if (!page.reportRequested) {
                return
            }
            page.reportRequested = false
            if (reported === 0 && failed === 0) {
                page.statusText = qsTr("No pending discovery")
            } else {
                page.statusText = failed > 0
                    ? qsTr("Discovery rejected or failed")
                    : qsTr("Discovery reported")
            }
        }
        onSyncFailed: function(message) {
            if (page.reportRequested) {
                page.reportRequested = false
                page.statusText = qsTranslate("Errors", message)
            }
        }
        onFavouriteSyncFailed: function(message) {
            page.statusText = qsTranslate("Errors", message)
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
                    page.statusText = qsTranslate("Errors", message)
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
                page.reportRequested = false
                page.statusText = qsTr("Card saved")
            }
        }
        onScanFailed: function(message) {
            page.statusText = qsTranslate("Errors", message)
        }
    }

    Component {
        id: discardConfirmationDialog
        Dialog {
            id: discardDialog
            property var returnPage: null
            acceptDestination: returnPage
            acceptDestinationAction: PageStackAction.Pop
            allowedOrientations: Orientation.All

            SilicaFlickable {
                anchors.fill: parent
                contentHeight: discardColumn.height
                Column {
                    id: discardColumn
                    width: parent.width
                    spacing: Theme.paddingLarge
                    DialogHeader {
                        dialog: discardDialog
                        title: qsTr("Discard unsaved card?")
                        cancelText: qsTr("Cancel")
                        acceptText: qsTr("Discard")
                    }
                    Label {
                        x: Theme.horizontalPageMargin
                        width: parent.width - 2 * Theme.horizontalPageMargin
                        text: qsTr("Your unsaved card will be lost.")
                        wrapMode: Text.WordWrap
                    }
                }
            }
            onAccepted: nfcScanner.discardScannedCard()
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
                    page.statusText = qsTranslate("Errors", response.error)
                }
            }
        }
    }

    Component {
        id: replaceConfirmationDialog
        Dialog {
            id: replaceDialog
            property var creatureToReplace: ({})
            allowedOrientations: Orientation.All

            SilicaFlickable {
                anchors.fill: parent
                contentHeight: replaceColumn.height

                Column {
                    id: replaceColumn
                    width: parent.width
                    spacing: Theme.paddingLarge

                    DialogHeader {
                        dialog: replaceDialog
                        title: qsTr("Replace creature?")
                        cancelText: qsTr("Cancel")
                        acceptText: qsTr("Replace")
                    }
                    Label {
                        x: Theme.horizontalPageMargin
                        width: parent.width - 2 * Theme.horizontalPageMargin
                        text: qsTr("%1 (%2) already exists. Replace it with the scanned card?").arg(creatureToReplace.name || creatureToReplace.creature_id_hex || "").arg(creatureToReplace.creature_id_hex || "")
                        wrapMode: Text.WordWrap
                    }
                }
            }

            onAccepted: {
                page.statusText = qsTr("Replacing ...")
                nfcScanner.saveScannedCard()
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
