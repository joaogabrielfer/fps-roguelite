# The teaser

These scripts make the teasers. The first film: 39 seconds, 1920x1080, 60 pictures a second. Everything sits on the beat of the chase song (140 beats a minute). Times in the scripts are in beats.

They work in `~/.cache/fps-teaser`, because the pictures between take many gigabytes. Copy the scripts there first. They read sounds, models and fonts from `~/.cache/fps-nights`.

| Script | What it does |
|---|---|
| `film.sh` | Plays a recorded run in the game without a window and films it. Uses the game's option `--film` |
| `pick.py`, `ring.py` | Find good moments in the recorded runs |
| `shoot.py` | Films gameplay through the player's eyes |
| `orbits.py` | Films a frozen moment with the camera going around it |
| `pieces.py` | Makes the fine models of the weapons and masks |
| `plan.py`, `scene.py` | The list of Blender shots, and the Blender scene that draws them |
| `comp.py` | Puts words, print look, flame and colours on the pictures |
| `edit.py` | The cut list, in beats. `edit.py all` makes the whole film, `edit.py still 45` one picture |
| `mus.py`, `sound.py` | The music, the sounds and the voice. `sound.py am_onyx af_nicole` makes one mix without voice and one for each voice |
| `join.sh` | Puts pictures and sound together into the three films |
| `storyboard_turn.py`, `storyboard.py` | The sketches for the second screenplay, `board/teaser.html`. The first writes the shots for `scene.py`, the second makes the pictures |
| `letters.py`, `slam.py` | Words as chiselled low-poly letters with blood, and the Blender scene in which they slam down and bleed |
| `wall.py` | The workshop wall with the calendar and the masks |
| `round2.py`, `sfx2.py` | Pictures, the short clip and the sounds of `board/teaser-2.html` |
| `watch.py`, `hear.py` | Check the film: sheets of pictures, and speech recognition over the voice |

The recorded runs only play right with the rules they were made with. After the rules change, record new ones and pick new moments.

The voice is Kokoro-82M (Apache 2.0), run with kokoro-onnx (MIT). Both are free and run on this computer.

## The second film

36 seconds without a voice. `film2.py` has the cut list in beats and puts every picture together, `mix2.py` makes the sound. Both read what the others leave in `~/.cache/fps-teaser/two`.

| Script | What it does |
|---|---|
| `act/drive.py`, `act/stage.py` | Play a scene through the headless game and keep it as a recording |
| `act/seeds.py`, `act/street.py`, `act/guns.py` | Find a good crowd, act the street (turn, slide, jump, shot), and play the same hands again with other guns |
| `act/shots2.py`, `act/king.py` | Film those recordings: from the eyes, around you while time stands still, and up along the King's float |
| `wallfilm.py` | The workshop wall: pages fly off, the camera jumps back, the masks turn to you. Also the match at the end |
| `turnfilm.py` | A weapon turns while its parts change. They are knocked off, or it's a clean cut |
| `peel.py`, `peeled.py` | A picture that is a page and is torn off |
| `letters.py`, `slam.py` | The words. Their list for `slam.py` is `words2.json` |
| `film2.py` | `sheet 16 28 .5 OUT.jpg` shows pictures, `all` makes the film, `all 40 44` only a piece of it |
| `mix2.py` | The band, the game and the sounds |

The first picture follows the last one, so the film can go around.

The paper is real, and all of it is public domain (CC0). From freesound.org, in the quality of the previews:
[a calendar page](https://freesound.org/s/611718/) by nomadas, [notebook pages](https://freesound.org/s/708680/) by Karla_Bezuidenhout, [page rips](https://freesound.org/s/365610/) by dnowik, [a paper tear](https://freesound.org/s/652982/) by mattfinarelli, [a fast rip](https://freesound.org/s/342541/) by sgrowe, [a very short rip](https://freesound.org/s/710163/) by omgitsjo. From OpenGameArt: [paper sounds](https://opengameart.org/node/127323) by Luckius.
