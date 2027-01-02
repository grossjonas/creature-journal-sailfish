import QtQuick 2.0
import Sailfish.Silica 1.0
import "../components" as Components
import "../components/AlbumLogic.js" as AlbumLogic
import "../components/CreatureLinks.js" as CreatureLinks
import "../components/Navigation.js" as Navigation

Page {
    id: page
    allowedOrientations: Orientation.All
    property var creatures: journalBridge.list()
    property var visibleCreatures: []
    property var settings: journalBridge.settings()
    property string searchQuery: ""
    property string sortCriteria: "newest"
    property string filterMode: "all"
    property string albumKind: ""
    property string albumValue: ""
    property string albumTitle: ""
    property string albumEmptyText: ""
    property bool previewOpen: false
    property bool openAfterSave: false
    property bool scanDialogOpen: false
    property int pendingScanAction: 0
    property var pendingScanCreature: ({})

    function timeFor(creature) {
        var latest = 0
        var found = creature.found || []
        for (var i = 0; i < found.length; ++i) {
            latest = Math.max(latest, Number(found[i].timestamp || found[i].time || 0))
        }
        return latest
    }

    function matchesQuery(creature, query) {
        var fields = [creature.name, creature.trait1, creature.trait2, creature.trait3,
            creature.secret, creature.creature_id_hex, creature.type]
        for (var i = 0; i < fields.length; ++i) {
            if (String(fields[i] || "").toLowerCase().indexOf(query) >= 0) {
                return true
            }
        }
        return false
    }

    function matchesFilter(creature) {
        if (albumKind) {
            return AlbumLogic.creatureMatchesAlbum(creature, {
                kind: albumKind,
                id: albumValue,
                name: albumTitle
            }, eventCache)
        }
        if (filterMode === "favourites") {
            return creature.favourite === true
        }
        if (filterMode === "verified") {
            return creature.verified === true
        }
        if (filterMode === "unverified") {
            return creature.verified !== true
        }
        return true
    }

    function compareCreatures(a, b) {
        var result = 0
        if (sortCriteria === "name") {
            var aName = String(a.name || "").toLowerCase()
            var bName = String(b.name || "").toLowerCase()
            result = aName < bName ? -1 : (aName > bName ? 1 : 0)
        } else if (sortCriteria === "type") {
            var aType = a.card_type === undefined ? String(a.type || "").toLowerCase() : Number(a.card_type)
            var bType = b.card_type === undefined ? String(b.type || "").toLowerCase() : Number(b.card_type)
            result = aType < bType ? -1 : (aType > bType ? 1 : 0)
        } else if (sortCriteria === "id") {
            var aId = a.creature_id_hex || ""
            var bId = b.creature_id_hex || ""
            result = aId < bId ? -1 : (aId > bId ? 1 : 0)
        } else if (sortCriteria === "event") {
            var aEvent = a.event_id_hex || ""
            var bEvent = b.event_id_hex || ""
            result = aEvent < bEvent ? -1 : (aEvent > bEvent ? 1 : 0)
        } else {
            var aTime = timeFor(a)
            var bTime = timeFor(b)
            if (aTime === 0 && bTime !== 0) {
                return 1
            }
            if (bTime === 0 && aTime !== 0) {
                return -1
            }
            result = sortCriteria === "oldest" ? aTime - bTime : bTime - aTime
        }
        if (result !== 0) {
            return result
        }
        var aId = a.creature_id_hex || ""
        var bId = b.creature_id_hex || ""
        return aId < bId ? -1 : (aId > bId ? 1 : 0)
    }

    function applyView() {
        var query = searchQuery.toLowerCase()
        var result = []
        for (var i = 0; i < creatures.length; ++i) {
            var creature = creatures[i]
            if (!matchesFilter(creature)) {
                continue
            }
            if (query.length > 0 && !matchesQuery(creature, query)) {
                continue
            }
            result.push(creature)
        }
        result.sort(compareCreatures)
        visibleCreatures = result
    }

    function reload() {
        creatures = journalBridge.list()
        sortCriteria = settings.sort_criteria || "newest"
        applyView()
    }

    function selectTab(target) {
        var action = Navigation.showTab(pageStack, target, function(url) { return Qt.resolvedUrl(url) })
        if (action === "scan") {
            nfcScanner.scan()
        }
    }

    function setSortCriteria(criteria) {
        var previous = sortCriteria
        sortCriteria = criteria
        applyView()
        var fields = {}
        fields.sort_criteria = criteria
        var response = journalBridge.updateSettings(fields)
        if (!response.ok) {
            sortCriteria = previous
            applyView()
            status.text = qsTranslate("Errors", response.error) || qsTr("Could not save setting")
        }
    }

    function setFilter(mode) {
        filterMode = mode
        applyView()
    }

    function sortIndex() {
        return Math.max(0, ["newest", "oldest", "name", "type", "id", "event"]
            .indexOf(sortCriteria))
    }

    function emptyText() {
        if (searchQuery.length > 0) {
            return qsTr("No creatures found matching \"%1\"").arg(searchQuery)
        }
        if (albumKind && albumEmptyText) {
            return albumEmptyText
        }
        if (filterMode === "favourites") {
            return qsTr("No favourites yet")
        }
        if (filterMode === "verified") {
            return qsTr("No verified creatures")
        }
        if (filterMode === "unverified") {
            return qsTr("No unverified creatures")
        }
        return qsTr("No creatures yet. Scan an NFC tag to get started!")
    }

    function scanOutcome(creature) {
        var entries = journalBridge.list()
        for (var i = 0; i < entries.length; ++i) {
            if (entries[i].creature_id_hex === creature.creature_id_hex) {
                return entries[i].card === creature.card ? "foundAgain" : "changed"
            }
        }
        return "new"
    }

    function continueScan(creature) {
        var outcome = scanOutcome(creature)
        openAfterSave = false
        if (outcome === "foundAgain") {
            previewOpen = false
            openAfterSave = true
            status.text = qsTr("Already discovered")
            nfcScanner.saveScannedCard()
            return
        }
        if (outcome === "new" && settings.autosave === true) {
            previewOpen = false
            openAfterSave = true
            nfcScanner.saveScannedCard()
            return
        }
        previewOpen = true
        pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), {
            creature: creature,
            preview: true,
            replace: outcome === "changed"
        })
    }

    function closeScanDialog() {
        if (scanDialogOpen) {
            scanDialogOpen = false
            pageStack.pop()
        }
    }

    function cancelScanDialog() {
        if (scanDialogOpen) {
            scanDialogOpen = false
            nfcScanner.cancelScan()
        }
    }

    function openSecretVideo(creature) {
        var url = CreatureLinks.autoOpenUrl(creature.secret)
        if (url.length > 0) {
            Qt.openUrlExternally(url)
        }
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

    Component.onCompleted: {
        reload()
        if (settings.onboarding_seen !== true) {
            pageStack.push(Qt.resolvedUrl("OnboardingPage.qml"))
        }
    }

    SilicaFlickable {
        id: list
        anchors.fill: parent
        anchors.bottomMargin: tabBar.height
        contentHeight: headerColumn.height + cardFlow.height + Theme.paddingLarge
        Column {
            id: headerColumn
            width: list.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: (page.albumTitle || qsTr("Creature Journal")) + (page.albumTitle ? "" : " (" + creatures.length + ")")
            }
            TextField {
                id: searchField
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                placeholderText: qsTr("Search creatures...")
                text: page.searchQuery
                onTextChanged: {
                    page.searchQuery = text
                    page.applyView()
                }
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: page.searchQuery.length > 0
                text: qsTr("Clear search")
                onClicked: {
                    page.searchQuery = ""
                    searchField.text = ""
                    page.applyView()
                }
            }
            ComboBox {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                label: qsTr("Sort")
                currentIndex: page.sortIndex()
                menu: ContextMenu {
                    MenuItem { text: qsTr("Newest first"); onClicked: page.setSortCriteria("newest") }
                    MenuItem { text: qsTr("Oldest first"); onClicked: page.setSortCriteria("oldest") }
                    MenuItem { text: qsTr("Name"); onClicked: page.setSortCriteria("name") }
                    MenuItem { text: qsTr("Type"); onClicked: page.setSortCriteria("type") }
                    MenuItem { text: qsTr("ID"); onClicked: page.setSortCriteria("id") }
                    MenuItem { text: qsTr("Event"); onClicked: page.setSortCriteria("event") }
                }
            }
            Components.CardSizeButton {
                anchors.horizontalCenter: parent.horizontalCenter
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: page.emptyText()
                visible: page.visibleCreatures.length === 0
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
        }
        Components.CardFlow {
            id: cardFlow
            y: headerColumn.height + Theme.paddingLarge
            entries: page.visibleCreatures
            cardSize: page.settings.card_size || 2
            availableWidth: list.width
            onEntryClicked: function(entry) {
                pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: entry })
            }
        }
        VerticalScrollDecorator { }
        PullDownMenu {
            visible: page.albumKind.length === 0
            MenuItem {
                text: qsTr("All creatures")
                onClicked: page.setFilter("all")
            }
            MenuItem {
                text: qsTr("Favourites")
                onClicked: page.setFilter("favourites")
            }
            MenuItem {
                text: qsTr("Verified")
                onClicked: page.setFilter("verified")
            }
            MenuItem {
                text: qsTr("Unverified")
                onClicked: page.setFilter("unverified")
            }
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
        anchors.bottom: tabBar.top
        anchors.horizontalCenter: parent.horizontalCenter
        width: parent.width - 2 * Theme.horizontalPageMargin
        horizontalAlignment: Text.AlignHCenter
        color: Theme.secondaryHighlightColor
        visible: text.length > 0
        wrapMode: Text.WordWrap
    }

    Components.AppTabBar {
        id: tabBar
        anchors.bottom: parent.bottom
        currentPage: "JournalPage.qml"
        onTabSelected: page.selectTab(target)
    }

    Connections {
        target: nfcScanner
        onScanStarted: {
            console.log("JournalPage: onScanStarted")
            previewOpen = false
            openAfterSave = false
            scanDialogOpen = true
            status.text = qsTr("Hold the card near the phone")
            pageStack.push(scanWaitingDialog)
        }
        onScanFinished: function(creature) {
            closeScanDialog()
            status.text = ""
            if (!creature.verified && settings.scan_unverified !== true) {
                confirmScan(1, creature)
                return
            }
            continueScan(creature)
        }
        onCardSaved: function(creature) {
            page.reload()
            status.text = qsTr("Card saved: %1").arg(creature.name || creature.creature_id_hex)
            openSecretVideo(creature)
            if (settings.sync_with_creaturedex !== false) {
                syncService.sync()
            }
            pendingScanAction = 0
            var shouldOpen = openAfterSave && !previewOpen
            openAfterSave = false
            if (previewOpen) {
                previewOpen = false
            } else if (shouldOpen) {
                pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: creature })
            }
        }
        onScanDiscarded: {
            closeScanDialog()
            previewOpen = false
            openAfterSave = false
            pendingScanAction = 0
        }
        onTeamCardScanned: function(creature) {
            closeScanDialog()
            confirmScan(2, creature)
        }
        onScanFailed: function(message) {
            console.log("JournalPage: onScanFailed: " + message)
            closeScanDialog()
            openAfterSave = false
            status.text = qsTranslate("Errors", message)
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
            status.text = qsTranslate("Errors", message)
        }
        onRegistrationFailed: function(message) {
            status.text = qsTranslate("Errors", message)
        }
    }

    Connections {
        target: syncService
        onCreatureChanged: page.reload()
        onSyncFinished: function(reported, failed) {
            page.reload()
            status.text = qsTr("Sync: %1 reported, %2 failed").arg(reported).arg(failed)
        }
        onSyncFailed: function(message) {
            status.text = qsTranslate("Errors", message)
        }
    }

    Connections {
        target: journalBridge
        onJournalChanged: {
            page.settings = journalBridge.settings()
            page.reload()
        }
        onSettingsChanged: function(settings) {
            page.settings = settings
            page.sortCriteria = settings.sort_criteria || "newest"
            page.applyView()
        }
    }

    Component {
        id: scanWaitingDialog
        Dialog {
            id: scanDialog
            allowedOrientations: Orientation.All

            SilicaFlickable {
                anchors.fill: parent
                contentHeight: scanColumn.height

                Column {
                    id: scanColumn
                    width: parent.width
                    spacing: Theme.paddingLarge

                    DialogHeader {
                        dialog: scanDialog
                        title: qsTr("Scan card")
                        cancelText: qsTr("Cancel")
                        acceptText: qsTr("Stop scan")
                    }
                    Label {
                        x: Theme.horizontalPageMargin
                        width: parent.width - 2 * Theme.horizontalPageMargin
                        text: qsTr("Hold your phone near the card")
                        horizontalAlignment: Text.AlignHCenter
                        wrapMode: Text.WordWrap
                    }
                }
            }
            onAccepted: page.cancelScanDialog()
            onRejected: page.cancelScanDialog()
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
                            ? (page.pendingScanCreature.verified
                                ? qsTr("Join team %1?").arg(page.pendingScanCreature.name || page.pendingScanCreature.creature_id_hex)
                                : qsTr("This team card has an invalid signature. Join its team anyway?"))
                            : qsTr("This card has an invalid signature. Save it anyway?")
                        wrapMode: Text.WordWrap
                    }
                }
            }
            onAccepted: {
                if (page.pendingScanAction === 2) {
                    page.joinTeam(page.pendingScanCreature)
                } else {
                    page.continueScan(page.pendingScanCreature)
                }
                page.pendingScanAction = 0
            }
            onRejected: {
                if (page.pendingScanAction === 1 || page.pendingScanAction === 2) {
                    nfcScanner.discardScannedCard()
                }
                page.pendingScanAction = 0
            }
        }
    }
}
