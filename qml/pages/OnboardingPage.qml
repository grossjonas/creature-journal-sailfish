import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property string statusText: ""

    function finish() {
        var fields = {}
        fields.onboarding_seen = true
        var response = journalBridge.updateSettings(fields)
        if (response.ok) {
            pageStack.pop()
        } else {
            statusText = qsTranslate("Errors", response.error) || qsTr("Could not save setting")
        }
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: page.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: qsTr("Welcome to Creature Journal!")
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: qsTr("Scan Creature Cards to add them to your journal and try to collect them all!")
                wrapMode: Text.WordWrap
            }
            SectionHeader {
                text: qsTr("Privacy")
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: qsTr("Your Player ID is randomly generated, with no personal details. A username you choose is stored on the server and may be shown publicly, e.g. in Creaturedex and event stats. You can reset it at any time.")
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Learn more at creaturecards.de")
                onClicked: Qt.openUrlExternally("https://creaturecards.de/about")
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Got it!")
                onClicked: page.finish()
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: page.statusText
                visible: text.length > 0
                color: Theme.secondaryHighlightColor
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
            }
        }
    }
}
