import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property var entries: []
    property string statusText: ""

    SilicaListView {
        id: list
        anchors.fill: parent
        model: page.entries
        header: Column {
            width: list.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: qsTr("Collections")
            }
            TextField {
                id: slug
                width: parent.width
                label: qsTr("Collection slug")
                placeholderText: qsTr("e.g. bill8")
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Load")
                onClicked: {
                    page.statusText = ""
                    apiClient.getCollection(slug.text)
                }
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: page.statusText
                visible: text.length > 0
                color: Theme.secondaryHighlightColor
            }
        }
        delegate: BackgroundItem {
            width: list.width
            height: nameLabel.height + typeLabel.height + Theme.paddingLarge * 2

            Column {
                x: Theme.horizontalPageMargin
                y: Theme.paddingLarge
                width: parent.width - 2 * Theme.horizontalPageMargin
                spacing: Theme.paddingSmall

                Label {
                    id: nameLabel
                    text: modelData.name + " (" + modelData.creature_id + ")"
                    color: Theme.primaryColor
                }
                Label {
                    id: typeLabel
                    text: modelData.creature_type
                    color: Theme.secondaryColor
                    font.pixelSize: Theme.fontSizeSmall
                }
            }
        }
        VerticalScrollDecorator { }
    }

    Connections {
        target: apiClient
        onCollectionLoaded: function(collection) {
            page.entries = collection.creatures || []
            page.statusText = qsTr("%1 cards loaded").arg(page.entries.length)
        }
        onRequestFailedFor: function(operation, message, status, playerId, creatureId) {
            if (operation === "getCollection") {
                page.statusText = message
            }
        }
    }
}
