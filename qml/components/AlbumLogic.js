.pragma library

function eventIdForFind(eventCache, discovery) {
    if (!eventCache || typeof eventCache.eventIdForFind !== "function" || !discovery) {
        return ""
    }
    var value = eventCache.eventIdForFind(
        Number(discovery.timestamp || discovery.time || 0),
        discovery.event_id || discovery.event || "")
    if (value === undefined || value === null) {
        return ""
    }
    return String(value).toUpperCase()
}

function eventForId(eventCache, eventId) {
    if (!eventCache || typeof eventCache.get !== "function" || !eventId) {
        return {}
    }
    var event = eventCache.get(String(eventId).toUpperCase())
    if (!event || !event.event_id) {
        return {}
    }
    return event
}

function eventLabel(eventCache, eventId) {
    var event = eventForId(eventCache, eventId)
    if (!event.event_id) {
        return String(eventId || "").toUpperCase()
    }
    return event.label || event.name || event.event_id
}

function creatureEventIds(creature, eventCache) {
    var result = {}
    var found = creature.found || []
    for (var i = 0; i < found.length; ++i) {
        var eventId = eventIdForFind(eventCache, found[i])
        if (eventId.length > 0) {
            result[eventId] = true
        }
    }
    return result
}

function typeKey(creature) {
    if (creature.resolved_type_id !== undefined && creature.resolved_type_id !== null) {
        return String(creature.resolved_type_id)
    }
    if (creature.card_type !== undefined && creature.card_type !== null) {
        return String(creature.card_type)
    }
    return String(creature.type || "Default")
}

function typeName(creature) {
    return String(creature.type || "Default")
}

function compareTypeAlbums(a, b) {
    var aNumber = Number(a.id)
    var bNumber = Number(b.id)
    if (!isNaN(aNumber) && !isNaN(bNumber) && aNumber !== bNumber) {
        return aNumber - bNumber
    }
    var aName = String(a.name).toLowerCase()
    var bName = String(b.name).toLowerCase()
    return aName < bName ? -1 : (aName > bName ? 1 : 0)
}

function compareEventAlbums(a, b) {
    var aDate = a.date || ""
    var bDate = b.date || ""
    if (aDate === bDate) {
        return 0
    }
    if (!aDate) {
        return 1
    }
    if (!bDate) {
        return -1
    }
    return aDate < bDate ? 1 : -1
}

function buildStatistics(creatures, eventCache) {
    creatures = creatures || []
    var statistics = {
        total: creatures.length,
        verified: 0,
        unverified: 0,
        favouriteCount: 0,
        typeAlbums: [],
        eventAlbums: []
    }
    var types = {}
    var eventCounts = {}

    for (var i = 0; i < creatures.length; ++i) {
        var creature = creatures[i]
        if (creature.verified === true) {
            statistics.verified += 1
        }
        if (creature.favourite === true) {
            statistics.favouriteCount += 1
        }

        var key = typeKey(creature)
        if (!types[key]) {
            types[key] = {
                kind: "type",
                id: key,
                name: typeName(creature),
                color: creature.type_color || "#d86830",
                count: 0
            }
        }
        types[key].count += 1

        var ids = creatureEventIds(creature, eventCache)
        for (var eventId in ids) {
            if (ids.hasOwnProperty(eventId)) {
                eventCounts[eventId] = (eventCounts[eventId] || 0) + 1
            }
        }
    }
    statistics.unverified = statistics.total - statistics.verified

    for (var typeId in types) {
        if (types.hasOwnProperty(typeId)) {
            statistics.typeAlbums.push(types[typeId])
        }
    }
    statistics.typeAlbums.sort(compareTypeAlbums)

    var events = []
    if (eventCache && typeof eventCache.events === "function") {
        events = eventCache.events() || []
    }
    var knownEvents = {}
    for (var eventIndex = 0; eventIndex < events.length; ++eventIndex) {
        var event = events[eventIndex]
        var knownId = String(event.event_id || "").toUpperCase()
        if (!knownId) {
            continue
        }
        knownEvents[knownId] = true
        if (eventCounts[knownId] !== undefined) {
            statistics.eventAlbums.push({
                kind: "event",
                id: knownId,
                label: event.label || event.name || knownId,
                count: eventCounts[knownId],
                date: event.start_date || ""
            })
        }
    }
    for (var unknownId in eventCounts) {
        if (eventCounts.hasOwnProperty(unknownId) && !knownEvents[unknownId]) {
            statistics.eventAlbums.push({
                kind: "event",
                id: unknownId,
                label: unknownId,
                count: eventCounts[unknownId],
                date: ""
            })
        }
    }
    statistics.eventAlbums.sort(compareEventAlbums)
    return statistics
}

function creatureMatchesAlbum(creature, album, eventCache) {
    if (!album) {
        return true
    }
    if (album.kind === "favourites") {
        return creature.favourite === true
    }
    if (album.kind === "type") {
        return typeKey(creature) === String(album.id || "")
            || typeName(creature) === album.name
    }
    if (album.kind === "event") {
        var ids = creatureEventIds(creature, eventCache)
        return ids[String(album.id || "").toUpperCase()] === true
    }
    return true
}
