.pragma library

function isYouTube(secret) {
    return /^youtu\.be\/[a-zA-Z0-9_-]+$/.test(String(secret || "").trim())
}

function normalizedUrl(secret) {
    var value = String(secret || "").trim()
    if (isYouTube(value)) {
        return "https://" + value
    }
    if (/^https?:\/\//i.test(value)) {
        return value
    }
    if (/^[a-zA-Z0-9][a-zA-Z0-9-]*\.[a-zA-Z]{2,}(?:\/.*)?$/.test(value)) {
        return "https://" + value
    }
    return ""
}

function autoOpenUrl(secret) {
    return String(secret || "").trim() === "youtu.be/xvFZjo5PgG0"
        ? "https://youtu.be/xvFZjo5PgG0"
        : ""
}
