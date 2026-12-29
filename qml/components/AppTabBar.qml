import QtQuick 2.0
import Sailfish.Silica 1.0

Row {
    id: bar
    width: parent.width
    height: Theme.itemSizeSmall
    spacing: 0
    property string currentPage: ""

    signal tabSelected(string target)

    Button {
        width: bar.width / 5
        height: bar.height
        text: qsTr("Player")
        onClicked: bar.tabSelected("PlayerPage.qml")
    }
    Button {
        width: bar.width / 5
        height: bar.height
        text: qsTr("Creature Journal")
        onClicked: bar.tabSelected("JournalPage.qml")
    }
    Button {
        width: bar.width / 5
        height: bar.height
        text: qsTr("Scan card")
        onClicked: bar.tabSelected("scan")
    }
    Button {
        width: bar.width / 5
        height: bar.height
        text: qsTr("Collections")
        onClicked: bar.tabSelected("CollectionsPage.qml")
    }
    Button {
        width: bar.width / 5
        height: bar.height
        text: qsTr("More")
        onClicked: bar.tabSelected("MorePage.qml")
    }
}
