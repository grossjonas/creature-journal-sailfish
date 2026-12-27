import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: page.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: qsTr("More")
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Sync discoveries")
                onClicked: syncService.sync()
            }
            Label {
                id: status
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                horizontalAlignment: Text.AlignHCenter
                color: Theme.secondaryHighlightColor
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: qsTr("Creature Cards: https://creaturecards.de")
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
        }
    }

    Connections {
        target: syncService
        onSyncFinished: function(reported, failed) {
            status.text = qsTr("Sync: %1 reported, %2 failed").arg(reported).arg(failed)
        }
        onSyncFailed: function(message) {
            status.text = message
        }
    }
}
