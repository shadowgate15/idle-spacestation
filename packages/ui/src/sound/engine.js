// Makes every sound of the game with Web Audio. `mod.rs` runs this once and sends it messages:
//   { hum: { fullness, voices: { reactor, fabrication, cooling, lifeSupport, construction } } }
//   { cue: "launch" | "stageFinished" | "milestone" | "shortageStarted" | "serviceOnline" |
//          "shortageCleared" | "upgrade" }
//   { settings: { humVolume, eventVolume, isMuted, playsInBackground } }
//   { isOutOfSight: true | false }
// Fullness and each voice's efficiency go from 0 to 1, and a voice that is silent is null.
// Volumes are percentages.

// Dioxus only holds the channel weakly, so without this it could be collected as garbage.
window.stationSoundChannel = dioxus;

if (!window.AudioContext) return;

// On an iPhone this makes the silent switch count, and lets the player's own music carry on.
if (navigator.audioSession) navigator.audioSession.type = "ambient";

const context = new AudioContext({ latencyHint: "balanced" });

// Everything is in D major, tuned so that the voices' overtones line up.
const D3 = 146.83;
const G3 = (D3 * 4) / 3;
const A3 = D3 * 1.5;
const D4 = D3 * 2;
const E4 = D3 * 2.25;
const F_SHARP_4 = D3 * 2.5;
const A4 = D3 * 3;
const B4 = (D3 * 10) / 3;
const D5 = D3 * 4;
const F_SHARP_5 = D3 * 5;
const A5 = D3 * 6;

// Time constants, in seconds. A change is all but done after three of them.
const HUM_CHANGES_OVER = 0.33;
const VOLUME_CHANGES_OVER = 0.06;
const FADES_OVER = 0.4;
// How long to wait for a fade before stopping, in milliseconds.
const FADED_AFTER = 2000;
// How often to look whether the context's time moves, in milliseconds.
const LOOKS_EVERY = 50;
// How long its time may stand still before the context is restarted, in milliseconds. Each restart
// that doesn't help doubles this up to the longest, for outputs that are slow to start or missing.
const STUCK_AFTER = 1000;
const LONGEST_STUCK_AFTER = 30000;
// How late a cue may still be played, in milliseconds.
const CUE_EXPIRES_AFTER = 1000;

function gain(value, output) {
    const node = context.createGain();
    node.gain.value = value;
    node.connect(output);
    return node;
}

function lowpass(frequency, output) {
    const node = context.createBiquadFilter();
    node.type = "lowpass";
    node.frequency.value = frequency;
    node.Q.value = 0.3;
    node.connect(output);
    return node;
}

// A steady tone. Harmonics are the loudness of each multiple of its frequency, from the first.
function tone(frequency, harmonics, output) {
    const node = context.createOscillator();
    const sines = new Float32Array([0, ...harmonics]);
    node.setPeriodicWave(
        context.createPeriodicWave(new Float32Array(sines.length), sines, {
            disableNormalization: true,
        }),
    );
    node.frequency.value = frequency;
    node.connect(output);
    node.start();
    return node;
}

// A slow wave added to a parameter. It returns the parameter for how far the wave reaches.
function wave(frequency, reach, ...parameters) {
    const depth = context.createGain();
    depth.gain.value = reach;
    for (const parameter of parameters) depth.connect(parameter);
    const node = context.createOscillator();
    node.frequency.value = frequency;
    node.connect(depth);
    node.start();
    return depth.gain;
}

function ease(parameter, value, over) {
    parameter.setTargetAtTime(value, context.currentTime, over);
}

// ---------- From the speakers inward ----------

// The limiter only matters if many sounds coincide. It also amplifies, which this gain undoes.
const speakers = gain(0.5, context.destination);
const limiter = context.createDynamicsCompressor();
limiter.threshold.value = -10;
limiter.knee.value = 8;
limiter.ratio.value = 10;
limiter.attack.value = 0.004;
limiter.release.value = 0.25;
limiter.connect(speakers);

// Closed while nothing may be heard.
const gate = gain(0, limiter);
const humVolume = gain(0, gate);
const cueVolume = gain(0, gate);

// A small, dark room, so that cues don't sit on top of the hum.
function room(output) {
    const length = Math.floor(context.sampleRate * 0.9);
    const echoes = context.createBuffer(2, length, context.sampleRate);
    for (let channel = 0; channel < 2; channel++) {
        const samples = echoes.getChannelData(channel);
        for (let i = 0; i < length; i++) {
            const done = i / length;
            const fadeIn = Math.min(1, i / 400);
            samples[i] = (Math.random() * 2 - 1) * Math.exp(-5.5 * done) * (1 - done) * fadeIn;
        }
    }
    const node = context.createConvolver();
    node.buffer = echoes;
    node.connect(lowpass(1100, gain(0.3, output)));
    return node;
}

const cues = gain(0.72, cueVolume);
cues.connect(room(cueVolume));

// ---------- The hum ----------

// In full balance the voices make a D major chord, with a sixth while something is being built.
// `drift` is how far out of tune a voice goes, in hundredths of a semitone. Swells are slow and never
// line up, so the hum doesn't seem to repeat.
const VOICES = {
    reactor: { pitch: D3, loudness: 1, drift: -16, side: 0, swell: 0.05 },
    fabrication: { pitch: A3, loudness: 0.75, drift: 38, side: -0.35, swell: 0.071 },
    cooling: { pitch: D4, loudness: 0.62, drift: -46, side: 0.35, swell: 0.061 },
    lifeSupport: { pitch: F_SHARP_4, loudness: 0.5, drift: 52, side: 0.1, swell: 0.083 },
    // The sixth, because another note of the chord would be lost among the others' overtones.
    construction: { pitch: B4, loudness: 0.5, drift: -44, side: -0.15, swell: 0.057 },
};

function makeVoice({ pitch, side, swell }, output) {
    const pan = context.createStereoPanner();
    pan.pan.value = side;
    pan.connect(output);
    const loudness = gain(0, pan);
    const swelling = gain(1, loudness);
    const main = tone(pitch, [0.6, 0.3, 0.16, 0.07, 0.03], swelling);
    // Very slightly sharp, which keeps the voice from sounding like a test tone.
    const twin = tone(pitch, [0.6, 0.25, 0.12], gain(0.28, swelling));
    const lowLoudness = gain(0, swelling);
    const low = tone(pitch / 2, [0.35, 0.3, 0.3, 0.2, 0.1], lowLoudness);
    wave(swell, 0.14, swelling.gain);
    return {
        loudness: loudness.gain,
        low: lowLoudness.gain,
        tunings: [main.detune, low.detune],
        twinTuning: twin.detune,
        wander: wave(swell * 3.1, 0, main.detune, low.detune),
        unevenness: wave(swell * 6.7, 0, swelling.gain),
    };
}

function makeHum(output) {
    const level = gain(0, output);
    const brightness = lowpass(620, level);
    const voices = {};
    for (const name in VOICES) voices[name] = makeVoice(VOICES[name], brightness);

    return ({ fullness, voices: efficiencies }) => {
        const set = (parameter, value) => ease(parameter, value, HUM_CHANGES_OVER);
        let evenPower = 0;
        let power = 0;
        for (const name in VOICES) {
            const { loudness, drift } = VOICES[name];
            const voice = voices[name];
            const efficiency = efficiencies[name];
            if (efficiency === null) {
                set(voice.loudness, 0);
                continue;
            }
            const lack = 1 - efficiency;
            const faded = loudness * (0.35 + 0.65 * efficiency);
            evenPower += loudness ** 2;
            power += faded ** 2;
            set(voice.loudness, faded);
            set(voice.low, name === "reactor" ? 0.35 + 0.55 * fullness : 0.3 * fullness);
            for (const tuning of voice.tunings) set(tuning, drift * lack);
            set(voice.twinTuning, 2.5 + drift * lack * 0.55);
            set(voice.wander, 14 * lack);
            set(voice.unevenness, 0.26 * lack);
        }
        // Voices fade against each other, but the hum as a whole stays as loud, so that a station
        // in trouble sounds uneasy rather than absent. That takes slightly more than the power
        // they lost, because voices that are out of tune no longer strengthen each other.
        const madeUp = (evenPower / power) ** 0.55;
        set(level.gain, 0.08 * (0.72 + 0.28 * fullness) * madeUp);
        set(brightness.frequency, 620 + 700 * fullness);
    };
}

// ---------- Cues ----------

// One soft note. Its overtones fade sooner than the note itself, as they do in a struck bar.
function note(after, pitch, loudness, length, attack) {
    const start = context.currentTime + 0.02 + after;
    for (const [multiple, share, life] of [
        [1, 1, 1],
        [2, 0.22, 0.5],
        [3, 0.07, 0.3],
    ]) {
        const node = context.createOscillator();
        const envelope = gain(0, cues);
        node.frequency.value = pitch * multiple;
        envelope.gain.setValueAtTime(0, start);
        envelope.gain.linearRampToValueAtTime(loudness * share, start + attack);
        envelope.gain.setTargetAtTime(0, start + attack, (length * life) / 4.5);
        node.connect(envelope);
        node.start(start);
        node.stop(start + attack + length * life * 1.6);
        // Otherwise the envelope would stay connected, and be worked out, for good.
        node.onended = () => envelope.disconnect();
    }
}

const CUES = {
    serviceOnline() {
        note(0, D3, 0.16, 1.5, 0.12);
        note(0.08, D4, 0.17, 1.4, 0.06);
        note(0.3, A4, 0.13, 1.4, 0.06);
    },
    upgrade() {
        note(0, F_SHARP_4, 0.18, 0.6, 0.02);
        note(0.11, A4, 0.17, 0.9, 0.02);
    },
    shortageStarted() {
        note(0, A3, 0.18, 0.9, 0.04);
        note(0.34, G3, 0.18, 1.3, 0.06);
        note(0.34, G3 * 1.008, 0.07, 1.3, 0.06);
    },
    shortageCleared() {
        note(0, G3, 0.2, 0.7, 0.04);
        note(0.24, A3, 0.19, 0.8, 0.04);
        note(0.48, D4, 0.19, 1.3, 0.05);
    },
    milestone() {
        note(0, D3, 0.15, 1.9, 0.05);
        note(0.13, A3, 0.13, 1.82, 0.05);
        note(0.26, D4, 0.13, 1.74, 0.05);
        note(0.39, F_SHARP_4, 0.1, 1.66, 0.05);
        note(0.52, A4, 0.09, 1.58, 0.05);
        note(0.65, D5, 0.055, 1.5, 0.05);
    },
    // Two chords, the second of them home: something large is set down in its place.
    stageFinished() {
        note(0, G3, 0.13, 0.9, 0.04);
        note(0, D4, 0.1, 0.9, 0.04);
        note(0.42, D3, 0.16, 2, 0.05);
        note(0.42, A3, 0.12, 1.9, 0.05);
        note(0.42, D4, 0.1, 1.8, 0.05);
        note(0.42, F_SHARP_4, 0.09, 1.7, 0.05);
    },
    // The longest: two chords swell towards a third, and from it notes go up and away.
    launch() {
        note(0, G3, 0.14, 1.5, 0.35);
        note(0, D4, 0.11, 1.5, 0.35);
        note(0.7, A3, 0.15, 1.5, 0.3);
        note(0.7, E4, 0.11, 1.5, 0.3);
        note(1.4, D3, 0.17, 4, 0.12);
        note(1.4, A3, 0.13, 3.8, 0.12);
        note(1.4, D4, 0.12, 3.6, 0.12);
        note(1.4, F_SHARP_4, 0.11, 3.4, 0.12);
        note(1.75, A4, 0.09, 3, 0.08);
        note(2.1, D5, 0.07, 2.8, 0.08);
        note(2.45, F_SHARP_5, 0.05, 2.6, 0.08);
        note(2.8, A5, 0.035, 2.6, 0.08);
    },
};

// ---------- When there is sound ----------

const setHum = makeHum(humVolume);
let hum = null;
let settings = null;
let isOutOfSight = false;
let stopping = 0;
let looking = 0;
let stuckAfter = STUCK_AFTER;
// Whether the context's time has been seen to move since it was last started or the player returned.
let isMoving = false;
// A cue that came while the context was starting, and when.
let waiting = null;

function mayBeHeard() {
    if (!settings || settings.isMuted) return false;
    return settings.playsInBackground || !(document.hidden || isOutOfSight);
}

// 60% is the loudness the sounds were chosen at, and the default in `settings.rs`.
function loudness(percent) {
    return (percent / 60) ** 1.5;
}

// Nothing is scheduled while the context's time stands still, because it would all pile up. Whatever
// changed meanwhile is caught up with here.
function follow() {
    if (context.state !== "running" || !isMoving) return;
    if (hum) setHum(hum);
    if (settings) {
        ease(humVolume.gain, loudness(settings.humVolume), VOLUME_CHANGES_OVER);
        ease(cueVolume.gain, loudness(settings.eventVolume), VOLUME_CHANGES_OVER);
    }
    ease(gate.gain, mayBeHeard() ? 1 : 0, FADES_OVER);
    if (waiting && performance.now() - waiting.since < CUE_EXPIRES_AFTER) CUES[waiting.cue]();
    waiting = null;
}

// In a browser, the press that allows sound is often also the one that brings a service online.
function play(cue) {
    if (!mayBeHeard()) return;
    if (context.state === "running" && isMoving) CUES[cue]();
    else waiting = { cue, since: performance.now() };
}

// Starts or stops the context, which costs nothing while it is stopped.
function update() {
    clearTimeout(stopping);
    if (mayBeHeard()) {
        // A browser refuses until the player has pressed something, and then this is tried again.
        if (context.state !== "running") context.resume().catch(() => {});
    } else if (context.state === "running") {
        stopping = setTimeout(() => context.suspend(), FADED_AFTER);
    }
    follow();
}

// An iPhone refuses sound to an app that it opened in the background, or that only just came to the
// front. The context then says that it is running, but its time stands still and nothing is heard
// until it is stopped and started again.
function watchTime() {
    clearInterval(looking);
    isMoving = false;
    if (context.state !== "running") return;
    const before = context.currentTime;
    const since = performance.now();
    looking = setInterval(() => {
        if (context.currentTime !== before) {
            clearInterval(looking);
            isMoving = true;
            stuckAfter = STUCK_AFTER;
            follow();
        } else if (mayBeHeard() && performance.now() - since > stuckAfter) {
            clearInterval(looking);
            stuckAfter = Math.min(stuckAfter * 2, LONGEST_STUCK_AFTER);
            // `update` starts it again, as it does whenever the context is stopped but may be heard.
            context.suspend().catch(() => {});
        }
    }, LOOKS_EVERY);
}

// Returning to an iPhone app, the first try to start again can come too early to succeed.
function onSightChange() {
    update();
    setTimeout(update, 500);
    if (mayBeHeard()) {
        stuckAfter = STUCK_AFTER;
        watchTime();
    }
}

// The answer may have changed while it was starting or stopping.
context.addEventListener("statechange", () => {
    watchTime();
    update();
});
// It may have started before anyone was listening.
watchTime();
document.addEventListener("visibilitychange", onSightChange);
for (const press of ["pointerup", "keydown"]) {
    document.addEventListener(
        press,
        () => {
            if (context.state !== "running") update();
        },
        true,
    );
}

while (true) {
    const message = await dioxus.recv();
    if ("cue" in message) {
        play(message.cue);
        continue;
    }
    if ("hum" in message) {
        hum = message.hum;
        follow();
        continue;
    }
    if ("settings" in message) settings = message.settings;
    if ("isOutOfSight" in message) {
        isOutOfSight = message.isOutOfSight;
        onSightChange();
        continue;
    }
    update();
}
