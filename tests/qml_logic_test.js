const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

function loadJs(file) {
    const sandbox = {};
    const source = fs.readFileSync(file, 'utf8').replace(/^\.pragma library\s*/, '');
    vm.runInNewContext(source, sandbox, { filename: file });
    return sandbox;
}

function extract(source, name) {
    const start = source.indexOf('    function ' + name + '(');
    assert(start >= 0, name + ' not found');
    const open = source.indexOf('{', start);
    let depth = 0;
    for (let i = open; i < source.length; ++i) {
        if (source[i] === '{') ++depth;
        if (source[i] === '}') {
            --depth;
            if (depth === 0) return source.slice(start, i + 1);
        }
    }
    throw new Error('unterminated function ' + name);
}

function decodeQml(value) {
    return value.replace(/\\n/g, '\n').replace(/\\"/g, '"').replace(/\\\\/g, '\\');
}

function decodeXml(value) {
    return value.replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
        .replace(/&#10;/g, '\n').replace(/&amp;/g, '&');
}

const album = loadJs('qml/components/AlbumLogic.js');
const events = [
    { event_id: '39C3', label: '39C3', start_date: '2026-12-27T00:00:00Z' },
    { event_id: 'E15E', label: 'Outside an event', is_fallback: true }
];
const eventCache = {
    events: () => events,
    get: id => events.find(event => event.event_id === String(id).toUpperCase()) || {},
    eventIdForFind: (timestamp, eventId) => {
        if (timestamp >= Date.parse('2026-12-27T00:00:00Z')) return '39C3';
        return eventId ? String(eventId).toUpperCase() : 'E15E';
    }
};
const creatures = [
    { card_type: 3, type: 'CYBER', verified: true, favourite: false,
        found: [{ timestamp: Date.parse('2026-12-28T00:00:00Z') }, { timestamp: Date.parse('2026-12-28T00:00:00Z'), event_id: '39C3' }] },
    { card_type: 1, type: 'Default', verified: false, favourite: true, found: [{ timestamp: 0, event_id: 'ab12' }] },
    { card_type: 2, type: 'Blueprint', verified: true, favourite: false, found: [{ timestamp: 0 }] }
];
const statistics = album.buildStatistics(creatures, eventCache);
assert.strictEqual(statistics.total, 3);
assert.strictEqual(statistics.verified, 2);
assert.strictEqual(statistics.unverified, 1);
assert.strictEqual(statistics.favouriteCount, 1);
assert.strictEqual(statistics.eventAlbums.find(album => album.id === '39C3').count, 1);
assert.strictEqual(statistics.eventAlbums.find(album => album.id === 'AB12').count, 1);
assert.strictEqual(album.creatureMatchesAlbum(creatures[0], { kind: 'event', id: '39C3' }, eventCache), true);
assert.strictEqual(album.creatureMatchesAlbum(creatures[1], { kind: 'event', id: '39C3' }, eventCache), false);
assert.strictEqual(album.typeKey({ card_type: 9, resolved_type_id: 1 }), '1');

const grid = loadJs('qml/components/CardGridLayout.js');
assert.strictEqual(grid.layout(400, 2).columns, 2);
assert.strictEqual(grid.layout(400, 2).pixelSize, 4);
assert.strictEqual(grid.layout(400, 3).columns, 3);
assert.strictEqual(grid.layout(400, 4).columns, 4);
assert.strictEqual(grid.layout(320, 4).columns, 3);
assert(grid.layout(0, 4).gridWidth > 0);

const navigation = loadJs('qml/components/Navigation.js');
const tabStack = {
    depth: 3,
    pushed: [],
    pop: () => { tabStack.depth -= 1; },
    push: url => { tabStack.pushed.push(url); tabStack.depth += 1; }
};
assert.strictEqual(navigation.showTab(tabStack, 'PlayerPage.qml', value => value), '');
assert.strictEqual(tabStack.depth, 2);
assert.deepStrictEqual(tabStack.pushed, ['PlayerPage.qml']);
assert.strictEqual(navigation.showTab(tabStack, 'scan', value => value), 'scan');
assert.strictEqual(tabStack.pushed.length, 1);
assert.strictEqual(navigation.showTab(tabStack, 'JournalPage.qml', value => value), '');
assert.strictEqual(tabStack.pushed.length, 1);

const card = loadJs('qml/components/CreatureCard.js');
const sprite = Buffer.alloc(722);
sprite[0] = 0xab;
const palette = Array.from({ length: 16 }, (_, index) => '#' + String(index).padStart(6, '0'));
const calls = [];
const context = {
    clearRect: () => {},
    fillRect: (...args) => calls.push({ args, color: context.fillStyle }),
    fillText: () => {},
    fillStyle: '', textBaseline: '', textAlign: '', font: ''
};
card.paintCard(context, { pixelSize: 1, spriteData: sprite.toString('base64'), palette, traits: [] });
assert.strictEqual(calls.length, 1445);
assert.deepStrictEqual(calls[0].args, [2, 2, 1, 1]);
assert.deepStrictEqual(calls[1].args, [3, 2, 1, 1]);
assert.deepStrictEqual(calls[38].args, [2, 3, 1, 1]);
calls.length = 0;
card.paintSprite(context, { pixelSize: 1, spriteData: sprite.toString('base64'), palette, frame: 0 });
assert.strictEqual(calls.length, 1444);
assert.deepStrictEqual(calls[0].args, [0, 0, 1, 1]);
assert.deepStrictEqual(calls[1].args, [1, 0, 1, 1]);

let iconStrokes = 0;
const iconContext = {
    save: () => {}, restore: () => {}, beginPath: () => {}, moveTo: () => {},
    lineTo: () => {}, closePath: () => {}, stroke: () => { iconStrokes += 1; }
};
for (const icon of ['file-neutral', 'sitemap', 'bolt', 'leaf', 'mountain', 'ghost', 'moon', 'sparkles', 'sword', 'shield']) {
    card.drawIcon(iconContext, icon, 10, 10, 10, '#ffffff');
}
assert(iconStrokes >= 10);

const grayContext = {
    data: new Uint8ClampedArray([255, 0, 0, 123]),
    getImageData: () => ({ data: grayContext.data }),
    putImageData: image => { grayContext.data = new Uint8ClampedArray(image.data); }
};
card.applyWashedOut(grayContext, 1, 1, 1, false);
assert.strictEqual(grayContext.data[0], 54);
assert.strictEqual(grayContext.data[1], 54);
assert.strictEqual(grayContext.data[2], 54);
assert.strictEqual(grayContext.data[3], 123);
const blurInput = new Uint8ClampedArray([
    255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255
]);
const blurred = card.blurredPixels(blurInput, 3, 1, 1);
assert.notDeepStrictEqual(Array.from(blurred), Array.from(blurInput));
for (let i = 3; i < blurred.length; i += 4) assert.strictEqual(blurred[i], 255);

const links = loadJs('qml/components/CreatureLinks.js');
assert.strictEqual(links.normalizedUrl(' youtu.be/abc_123 '), 'https://youtu.be/abc_123');
assert.strictEqual(links.normalizedUrl('example.com/path'), 'https://example.com/path');
assert.strictEqual(links.normalizedUrl('not a link'), '');
assert.strictEqual(links.autoOpenUrl('youtu.be/xvFZjo5PgG0'), 'https://youtu.be/xvFZjo5PgG0');
assert.strictEqual(links.autoOpenUrl('youtu.be/other'), '');

const journalSource = fs.readFileSync('qml/pages/JournalPage.qml', 'utf8');
const same = { creature_id_hex: 'D08C', card: 'same' };
const changed = { creature_id_hex: 'D08C', card: 'different' };
const fresh = { creature_id_hex: 'FFFF', card: 'fresh' };
const journal = {
    journalBridge: { list: () => [{ creature_id_hex: 'D08C', card: 'same' }] },
    settings: { autosave: false }, status: { text: '' }, previewOpen: false, openAfterSave: false,
    saved: 0, pushed: [],
    nfcScanner: { saveScannedCard: () => { journal.saved += 1; } },
    pageStack: { push: (url, properties) => journal.pushed.push({ url, properties }) },
    Qt: { resolvedUrl: value => value }, qsTr: text => text
};
vm.createContext(journal);
vm.runInContext(extract(journalSource, 'scanOutcome'), journal);
vm.runInContext(extract(journalSource, 'continueScan'), journal);
assert.strictEqual(journal.scanOutcome(same), 'foundAgain');
assert.strictEqual(journal.scanOutcome(changed), 'changed');
assert.strictEqual(journal.scanOutcome(fresh), 'new');
journal.continueScan(fresh);
assert.strictEqual(journal.previewOpen, true);
assert.strictEqual(journal.pushed[0].properties.replace, false);
journal.previewOpen = false;
journal.continueScan(changed);
assert.strictEqual(journal.pushed[1].properties.replace, true);
journal.settings.autosave = true;
journal.previewOpen = false;
journal.continueScan(fresh);
assert.strictEqual(journal.saved, 1);
assert.strictEqual(journal.openAfterSave, true);
journal.previewOpen = false;
journal.continueScan(same);
assert.strictEqual(journal.saved, 2);

const onboardingSource = fs.readFileSync('qml/pages/OnboardingPage.qml', 'utf8');
const onboarding = {
    journalBridge: { updateSettings: fields => ({ ok: true, result: fields }) },
    pageStack: { pop: () => { onboarding.popped = true; } },
    qsTr: text => text,
    popped: false
};
vm.createContext(onboarding);
vm.runInContext(extract(onboardingSource, 'finish'), onboarding);
onboarding.finish();
assert.strictEqual(onboarding.popped, true);

const creatureSource = fs.readFileSync('qml/pages/CreaturePage.qml', 'utf8');
const detail = {
    page: { preview: false },
    creature: { found: [
        { timestamp: 100, sync: 'counted', event_id: 'OLD' },
        { timestamp: 200, sync: 'pending' },
        { timestamp: 300, sync: 'counted', event_id: 'NEW' }
    ] }
};
vm.createContext(detail);
vm.runInContext(extract(creatureSource, 'foundDiscoveries'), detail);
assert.deepStrictEqual(Array.from(detail.foundDiscoveries(), entry => entry.event_id), ['NEW', 'OLD']);
detail.creature.found = [{ timestamp: 400, sync: 'pending' }];
assert.strictEqual(detail.foundDiscoveries()[0].timestamp, 400);
detail.page.preview = true;
assert(detail.foundDiscoveries()[0].timestamp > 0);

const playerSource = fs.readFileSync('qml/pages/PlayerPage.qml', 'utf8');
const profile = {
    player: { registered_at: 0, team_card: { creature_id_hex: 'D08C' } },
    Qt: { resolvedUrl: value => value, formatDateTime: () => '2026-01-02' },
    qsTr: text => ({ arg: value => text.replace('%1', value) }),
    pageStack: { push: (url, properties) => { profile.pushed = { url, properties }; } }
};
vm.createContext(profile);
vm.runInContext(extract(playerSource, 'registeredLabel'), profile);
vm.runInContext(extract(playerSource, 'openTeamCard'), profile);
assert.strictEqual(profile.registeredLabel(), '');
profile.player.registered_at = 1;
assert.strictEqual(profile.registeredLabel(), 'Playing since: 2026-01-02');
profile.openTeamCard();
assert.strictEqual(profile.pushed.properties.creature.creature_id_hex, 'D08C');

const collectionSource = fs.readFileSync('qml/pages/CollectionsPage.qml', 'utf8');
const entryA = { creature_id: 'A', sprite_data: 'QQ==', palette: [], type_color: '#111111' };
const entryB = { creature_id: 'B', sprite_data: 'Qg==', palette: [], type_color: '#222222' };
const collection = {
    collectionCache: { get: () => ({ entries: [{}], icon_id: 'B' }) },
    journalBridge: {
        collectionCards: () => [entryA, entryB],
        inCollection: () => [{ creature_id_hex: 'A' }]
    }
};
vm.createContext(collection);
vm.runInContext(extract(collectionSource, 'info'), collection);
const info = collection.info({ slug: 'test', amount: 2 });
assert.strictEqual(info.found, 1);
assert.strictEqual(info.progress, 0.5);
assert.strictEqual(info.preview, entryB);
assert.strictEqual(info.complete, false);

function readCatalog(file) {
    const source = fs.readFileSync(file, 'utf8');
    const result = {};
    for (const context of source.matchAll(/<context>\s*<name>([\s\S]*?)<\/name>([\s\S]*?)<\/context>/g)) {
        const name = decodeXml(context[1]);
        result[name] = {};
        for (const message of context[2].matchAll(/<message>\s*<source>([\s\S]*?)<\/source>\s*<translation>([\s\S]*?)<\/translation>\s*<\/message>/g)) {
            result[name][decodeXml(message[1])] = decodeXml(message[2]);
        }
    }
    return result;
}
const germanCatalog = readCatalog('translations/creature-journal-sailfish_de.ts');
const englishCatalog = readCatalog('translations/creature-journal-sailfish_en.ts');
const qmlFiles = [];
function walk(directory) {
    for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
        const file = path.join(directory, entry.name);
        if (entry.isDirectory()) walk(file);
        else if (file.endsWith('.qml')) qmlFiles.push(file);
    }
}
walk('qml');
for (const file of qmlFiles) {
    const source = fs.readFileSync(file, 'utf8');
    const name = path.basename(file);
    const strings = new Set();
    for (const match of source.matchAll(/qsTr\(\s*"((?:\\.|[^"\\])*)"/g)) strings.add(decodeQml(match[1]));
    for (const text of strings) {
        assert(germanCatalog[name] && Object.prototype.hasOwnProperty.call(germanCatalog[name], text), 'Missing German catalog entry: ' + name + ': ' + text);
        assert(englishCatalog[name] && Object.prototype.hasOwnProperty.call(englishCatalog[name], text), 'Missing English catalog entry: ' + name + ': ' + text);
        const sourcePlaceholders = text.match(/%\d+/g) || [];
        const germanPlaceholders = germanCatalog[name][text].match(/%\d+/g) || [];
        assert.deepStrictEqual(germanPlaceholders, sourcePlaceholders, 'Placeholder mismatch: ' + name + ': ' + text);
    }
}
assert(germanCatalog['OnboardingPage.qml']['Welcome to Creature Journal!']);
assert(germanCatalog['OnboardingPage.qml']['Privacy']);
assert.strictEqual(germanCatalog.Errors['NFC scan timed out'], 'Zeitüberschreitung beim NFC-Scan');
assert.strictEqual(englishCatalog.Errors['NFC scan timed out'], 'NFC scan timed out');
console.log('QML logic, onboarding, scan flow, and translation catalogs: ok');
