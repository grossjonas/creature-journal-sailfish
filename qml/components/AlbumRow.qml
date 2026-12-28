import QtQuick 2.0
import Sailfish.Silica 1.0

BackgroundItem {
    id: row

    property string albumLabel: ""
    property int albumCount: 0
    property color albumColor: Theme.primaryColor
    property bool albumEnabled: true

    x: Theme.horizontalPageMargin
    width: parent.width - 2 * Theme.horizontalPageMargin
    height: Theme.itemSizeSmall
    enabled: albumEnabled

    Row {
        anchors.fill: parent
        anchors.leftMargin: Theme.paddingLarge
        anchors.rightMargin: Theme.paddingLarge

        Label {
            anchors.left: parent.left
            anchors.right: countLabel.left
            anchors.verticalCenter: parent.verticalCenter
            text: row.albumLabel
            color: row.albumEnabled ? row.albumColor : Theme.secondaryColor
            verticalAlignment: Text.AlignVCenter
            wrapMode: Text.WordWrap
        }
        Label {
            id: countLabel
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            text: row.albumCount
            color: row.albumEnabled ? Theme.highlightColor : Theme.secondaryColor
            font.bold: true
            horizontalAlignment: Text.AlignRight
        }
    }
}
