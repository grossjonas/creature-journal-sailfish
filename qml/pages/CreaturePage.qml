import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property var creature: ({})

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
        }
    }
}
