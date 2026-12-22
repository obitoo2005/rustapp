"""Compose release renderer frames at their recorded positions on the user's wallpaper."""
from pathlib import Path
import json
from PIL import Image

root = Path('target/motion')
paper = Image.open('assets/home/wave.png').convert('RGB')
timeline = json.loads((root / 'timeline.json').read_text())
frames = []
closeups = []
for i, layers in enumerate(timeline):
    frame = paper.copy()
    for name, x, y in layers:
        with Image.open(root / name) as layer:
            frame.paste(layer, (x, y), layer)
    # Detail views are unscaled crops of the same composed frame.
    if i < 66:
        x, y = (paper.width-730)//2, paper.height-188
    elif i < 177:
        x, y = (paper.width-730)//2, 0
    else:
        x, y = paper.width-730, 310
    closeups.append(frame.crop((x, y, x+730, y+188)))
    frame.thumbnail((1000, 640), Image.Resampling.LANCZOS)
    frames.append(frame)
    if i in (35, 85, 136, 190, 226):
        frame.save(f'evidence/motion-{i}.png')
frames[0].save('evidence/interaction.webp', save_all=True, append_images=frames[1:],
               loop=0, quality=90, method=3, duration=[17,16,17]*(len(frames)//3))

closeups[0].save('evidence/glass-detail.webp', save_all=True, append_images=closeups[1:],
                 loop=0, quality=95, method=3, duration=[17,16,17]*(len(frames)//3))
