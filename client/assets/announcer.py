"""Record the announcer into web/voice: kill streaks, and the jokes in quips.txt and deaths.txt.

The voices are synthetic and described in words, not cloned from anyone. The model is
Qwen3-TTS VoiceDesign (Apache 2.0). Needs mlx-audio and ffmpeg:

    python client/assets/announcer.py [model path] [line ...]
"""
import pathlib
import subprocess
import sys
import tempfile
import wave

import mlx.core as mx
import numpy as np
from mlx_audio.tts.utils import load

VOICE = (
    "A huge, deep, gravelly male arcade announcer from an over-the-top nineties wrestling show. "
    "He screams at the top of his lungs with ridiculous, cheesy excitement, stretching his vowels, "
    "growling and laughing with delight. Extremely loud, theatrical and hyped."
)
COMEDIAN = (
    "A big, deep-voiced Black American comedian from Atlanta hosting a wild arcade game show. "
    "Natural Southern African American accent and rhythm, hilarious timing, warm and loud. "
    "He hollers with total disbelief and delight, stretching his vowels, almost laughing."
)
HECKLER = (
    "A goofy, cocky young man heckling a friend, gleefully mocking him. He shouts one single word, "
    "stretching the vowel for a very long time, rising in pitch, loud and gloating, delighted with himself."
)
DOOMED = (
    "A loud, deep-voiced man yelling one single stretched-out word in absurd despair, like a cartoon character who "
    "just lost everything. Full volume from the very first instant, long held open 'ah' vowel, slightly falling in pitch at the end."
)
NEWSREEL = (
    "A fast-talking 1940s American newsreel narrator, a middle-aged man with a crisp, nasal, theatrical mid-Atlantic accent. "
    "Bright, brassy, breathless and hugely enthusiastic, punching every headline and rising to a triumphant finish."
)
# The number is the random seed of the chosen take: clear words, short, one matching voice.
LINES = {
    "2": (6, "Twoooo kills! Ohhh yeah!"),
    "3": (2, "Threeee kills! Somebody call the cops!"),
    "4": (1, "Fourrr kills! Oh, the humanity!"),
    "5": (5, "¡Cinco! ¡VERGATARIO!"),  # Venezuelan for magnificent, said with pride.
    "6": (8, "SIX kills! Absolutely disgusting!"),
    "7": (7, "SEVEN kills! Are you even human?!"),
    "8": (6, "EIGHT kills! Mamma mia!"),
    "9": (3, "Niiiine kills! This is ridiculous!"),
    "10": (1, "TEN KILLS! LEGENDARY!"),
    "unstoppable": (1, "UNSTOPPABLE! Ha ha haaa!"),
    "invincible": (6, "INVINCIBLLLE!"),
    "burn": (5, "BURRRRRRRRN!"),
    "faaah": (6, "Faaaaaaaahhhhhhhh!"),
}
# One joke per line, also shown on the death banner. SEEDS picks the take of each, in order.
SEEDS = [1, 3, 3, 4, 1, 5, 2, 4, 6, 4, 1, 2, 4, 3, 3, 1, 3, 3, 2, 3, 2, 1, 3, 3, 9, 6, 10, 6]
DEATHS = (pathlib.Path(__file__).parent / "deaths.txt").read_text().splitlines()
LINES |= {f"death{n}": take for n, take in enumerate(zip(SEEDS, DEATHS, strict=True), 1)}
# The first quick kill is spelled for the ear here and for the eye in quips.txt.
QUIPS = (pathlib.Path(__file__).parent / "quips.txt").read_text().splitlines()
QUIP_SEEDS = [7, 1, 3, 1, 4, 11]
QUIPS[0] = "Shiiiiiiiiiiiiii!"
LINES |= {f"quick{n}": take for n, take in enumerate(zip(QUIP_SEEDS, QUIPS, strict=True), 1)}
# The front pages at the end of the campaign, see client/src/ending.rs.
LINES |= {
    "paper1": (2, "Extra! Extra! The mind virus is deleted! Common sense returns to Denver!"),
    "paper2": (2, "Taxes cut! Local man finds his own money, in his own pocket!"),
    "paper3": (4, "Crime gives up, and gets a job! Streets so clean, the raccoons complain!"),
    "paper4": (2, "Parents to raise their own children! Experts are stunned!"),
    "paper5": (2, "Science is back! Two plus two, still four!"),
    "paper6": (4, "Denver is free! And the airport? Still under construction!"),
}
OTHERS = {f"paper{n}": NEWSREEL for n in range(1, 7)} | {"burn": HECKLER, "faaah": DOOMED} | {f"quick{n}": COMEDIAN for n in range(1, 7)} | {f"death{n}": COMEDIAN for n in range(25, 29)}
# Trim silence, pitch the voice down to a giant's, add weight, grit and a stadium echo, then level every line the same.
FINISH = (
    "silenceremove=start_periods=1:start_threshold=-42dB,areverse,"
    "silenceremove=start_periods=1:start_threshold=-42dB,areverse,"
    "asetrate=24000*0.8,aresample=44100,atempo=1.2,"
    "bass=g=5:f=130,treble=g=3:f=3500,acompressor=threshold=-20dB:ratio=5:attack=3:release=80,"
    "apad=pad_dur=0.4,aecho=0.85:0.75:70|150|290:0.28|0.18|0.10,"
    "loudnorm=I=-13:TP=-1.5:LRA=7"
)
# The shout over your own death rings across a canyon instead.
CANYON = FINISH.replace("pad_dur=0.4", "pad_dur=1.7").replace(
    "aecho=0.85:0.75:70|150|290:0.28|0.18|0.10", "aecho=0.8:0.8:90|330|660|990|1320:0.25|0.55|0.36|0.22|0.12"
)
# An old cinema: no lows, no highs, a little too loud for the film.
CINEMA = (
    "silenceremove=start_periods=1:start_threshold=-42dB,areverse,silenceremove=start_periods=1:start_threshold=-42dB,areverse,"
    "highpass=f=320,lowpass=f=3600,acompressor=threshold=-22dB:ratio=6:attack=3:release=80,"
    "apad=pad_dur=0.3,aecho=0.9:0.5:45:0.18,loudnorm=I=-14:TP=-1.5:LRA=7"
)


def main():
    model = load(sys.argv[1] if len(sys.argv) > 1 else "mlx-community/Qwen3-TTS-12Hz-1.7B-VoiceDesign-8bit")
    out = pathlib.Path(__file__).resolve().parents[2] / "web" / "voice"
    out.mkdir(exist_ok=True)
    for name in sys.argv[2:] or LINES:
        seed, text = LINES[name]
        mx.random.seed(seed)
        parts = model.generate_voice_design(text, instruct=OTHERS.get(name, VOICE), language="Spanish" if "¡" in text else "English", max_tokens=90)
        audio = np.concatenate([np.array(p.audio) for p in parts])
        with tempfile.NamedTemporaryFile(suffix=".wav") as raw:
            with wave.open(raw.name, "wb") as w:
                w.setparams((1, 2, model.sample_rate, 0, "NONE", ""))
                w.writeframes((np.clip(audio, -1, 1) * 32767).astype("<i2").tobytes())
            subprocess.run(
                ["ffmpeg", "-y", "-v", "error", "-i", raw.name, "-af", CINEMA if name.startswith("paper") else CANYON if name == "faaah" else FINISH, "-ar", "44100", "-ac", "1",
                 "-b:a", "96k", str(out / f"{name}.mp3")],
                check=True,
            )
        print(name, round(len(audio) / model.sample_rate, 2), "s")


main()
