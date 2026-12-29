.pragma library

function showTab(pageStack, target, resolve) {
    while (pageStack.depth > 1) {
        pageStack.pop()
    }
    if (target === "scan") {
        return "scan"
    }
    if (target !== "JournalPage.qml") {
        pageStack.push(resolve(target))
    }
    return ""
}
