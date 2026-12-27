"""Record the bosses and the champions into web/voice/cast, from characters.txt.

Each line of characters.txt is: file name | random seed of the chosen take | words.
Every voice is synthetic and described in words. None is cloned from a recording of anyone.
Same model and needs as announcer.py:

    python client/assets/characters.py [model path] [line ...]
"""
import pathlib
import re
import subprocess
import sys
import tempfile
import wave

HERE = pathlib.Path(__file__).resolve().parent
# Who is speaking, how much deeper or higher the giant is than the actor, and an effect.
VOICES = {
    "RedRocks": ("A booming, hoarse old German man with a thick German accent, hyping a rave like a superstar techno DJ. Loud, pompous and ecstatic.", 0.86, "hall"),
    "CasaBonita": ("A jolly, enormous Mexican restaurant host with a thick Mexican accent and a rich belly voice, cheerful and slightly menacing, shouting over a full dining room.", 0.86, "hall"),
    "Tennyson": ("A bored, nasal, elderly American bureaucrat with a dry, flat, contemptuous monotone, stretching every word with petty satisfaction.", 0.88, "hall"),
    "MeowWolf": ("A dramatic, breathy, theatrical woman, an all-seeing cosmic oracle who is deeply offended. Slow, trembling and intense.", 0.84, "ghost"),
    "Confluence": ("A Russian aristocrat with an extremely deep, resonant operatic bass voice and a thick Russian accent. Slow, pompous, furious and theatrical. The lowest male voice imaginable.", 0.72, "hall"),
    "Denver": ("An old-time American train conductor with a loud, singsong, gravelly call, pompous and gleefully unhelpful.", 0.86, "hall"),
    "Coors": ("A gigantic monster with an extremely deep, guttural, growling, gravelly bass voice, slow, threatening and a little stupid. The lowest male voice imaginable.", 0.8, "hall"),
    "Larimer": ("A wheezing, icy, raspy old male villain, shivering and cackling, with a cold hissing whisper that rises to a shout.", 0.84, "ghost"),
    "Mall": ("A calm, bright, overly polite American woman making a recorded announcement on public transport. Perfectly even and cheerful.", 0.94, "radio"),
    "Capitol": ("A relentlessly upbeat, earnest American politician in his late forties, a clear, youthful tenor with the warm pep of a school principal at an assembly. Smiling, breathless, fast and folksy.", 0.93, "hall"),
    "Secretary": ("A brisk, stern American woman in her early sixties, a government official, firm and clipped, lecturing on television with icy, indignant confidence.", 0.97, "hall"),
    "ArtMuseum": ("A furious young American woman activist screaming into a megaphone at a protest, shrill, accusing and out of breath.", 0.9, "radio"),
    "WashPark": ("A tiny, squeaky, furious old garden gnome, a high, pinched, nagging little male voice, outraged about the rules.", 1.18, "hall"),
    "Cheesman": ("The ghost of a grumpy old German philosopher with a thick German accent, hollow, moaning and trembling, dramatic and spooky.", 0.86, "ghost"),
    "Colfax": ("A flat, slow, deep male robot voice, emotionless, mechanical and menacing, with a pause after every phrase.", 0.8, "robot"),
    "CityPark": ("A honking, nasal, quacking cartoon goose who chairs a committee, loud, bossy, shrill and rattled.", 1.12, "hall"),
    "Zoo": ("A gigantic talking bear with an extremely deep, rumbling, growling, good-natured bass voice, slow, hungry and boisterous. The lowest male voice imaginable.", 0.72, "hall"),
    "Airport": ("A demonic, snarling male voice from hell, deep, raspy and evil, slowly savouring every word, then shouting.", 0.76, "ghost"),
    "Underground": ("A cold, brilliant, condescending male supervillain with a deep, silky, precise British voice, supremely calm and smug.", 0.82, "robot"),
    "Hero1": ("A tech billionaire in his early fifties with a low, soft, flat male baritone and a faint South African accent worn down by years in America. He mumbles quietly and haltingly, with awkward pauses and a small dry chuckle at his own joke. Not excited, not loud, deep chest voice.", 1.0, "near"),
    "Hero2": ("A witty male professor in his late fifties with a warm, low baritone and a light Lebanese and Montreal accent. Playful, sarcastic, savouring every word with mock grandeur. Deep adult male voice, medium loud.", 1.0, "near"),
    "Hero3": ("A stocky, muscular American man in his fifties, a podcast host and fight commentator, with a deep, husky, gravelly low male voice. Amazed and laughing, relaxed bro talk, chest voice, not screaming.", 1.0, "near"),
    "Hero4": ("A young American man, a debater, with a nasal, reedy tenor voice, speaking extremely fast, clipped and precise, in a flat rapid staccato. Smug, dry and unimpressed. Adult male, not shouting.", 1.03, "near"),
    "Hero5": ("A Canadian man in his early sixties, a psychology professor from Alberta, with a thin, creaky, strained, froggy male voice full of vocal fry. Intense, grave and scolding, close to tears, with a prairie accent. Adult male tenor, not shouting.", 0.82, "near"),
    "Hero6": ("Voz de hombre adulto, barítono grave y áspero, argentino rioplatense de Buenos Aires con entonación porteña muy marcada. Un político enojado y eufórico que ruge en un acto, con voz de pecho profunda, nunca aguda.", 0.93, "near"),
}
TRIM = "silenceremove=start_periods=1:start_threshold=-42dB,areverse,silenceremove=start_periods=1:start_threshold=-42dB,areverse,"
EFFECTS = {
    "near": "apad=pad_dur=0.15,aecho=0.9:0.5:40:0.12,",
    "hall": "bass=g=5:f=130,apad=pad_dur=0.4,aecho=0.85:0.7:70|150|290:0.26|0.17|0.1,",
    "ghost": "bass=g=4:f=130,chorus=0.7:0.8:45|60:0.35|0.3:0.3|0.4:2|1.4,apad=pad_dur=0.6,aecho=0.8:0.75:110|230|410:0.38|0.27|0.16,",
    "radio": "highpass=f=380,lowpass=f=3800,acrusher=bits=9:mix=0.25,apad=pad_dur=0.35,aecho=0.85:0.6:90|180:0.22|0.12,",
    "robot": "flanger=delay=4:depth=1.5:regen=60:speed=0.3,acrusher=bits=8:mix=0.35,bass=g=5:f=120,apad=pad_dur=0.4,aecho=0.85:0.6:14|80:0.5|0.2,",
}


def lines():
    rows = (HERE / "characters.txt").read_text().splitlines()
    return {name: (int(seed), text) for name, seed, text in (row.split("|") for row in rows)}


def speaker(name):
    return name.split("-")[0] if name.startswith("Hero") else re.sub(r"\d+$", "", name)


def take(model, name, seed, text):
    import mlx.core as mx
    import numpy as np

    mx.random.seed(seed)
    parts = model.generate_voice_design(text, instruct=VOICES[speaker(name)][0], language="Spanish" if "¡" in text else "English", max_tokens=90)
    return np.concatenate([np.array(p.audio) for p in parts])


def finish(name, audio, rate, out):
    import numpy as np

    _, pitch, effect = VOICES[speaker(name)]
    with tempfile.NamedTemporaryFile(suffix=".wav") as raw:
        with wave.open(raw.name, "wb") as w:
            w.setparams((1, 2, rate, 0, "NONE", ""))
            w.writeframes((np.clip(audio, -1, 1) * 32767).astype("<i2").tobytes())
        sound = (
            f"{TRIM}asetrate={rate * pitch:.0f},aresample=44100,atempo={max(1 / pitch * 0.97, 0.8):.3f},"
            f"acompressor=threshold=-20dB:ratio=4:attack=3:release=80,{EFFECTS[effect]}loudnorm=I=-14:TP=-1.5:LRA=7"
        )
        subprocess.run(["ffmpeg", "-y", "-v", "error", "-i", raw.name, "-af", sound, "-ar", "44100", "-ac", "1", "-b:a", "80k", str(out / f"{name}.mp3")], check=True)


def main():
    from mlx_audio.tts.utils import load

    model = load(sys.argv[1] if len(sys.argv) > 1 else "mlx-community/Qwen3-TTS-12Hz-1.7B-VoiceDesign-8bit")
    out = HERE.parents[1] / "web" / "voice" / "cast"
    out.mkdir(exist_ok=True)
    script = lines()
    for name in sys.argv[2:] or script:
        finish(name, take(model, name, *script[name]), model.sample_rate, out)
        print(name)


if __name__ == "__main__":
    main()
