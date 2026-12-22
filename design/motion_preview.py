"""Compose release renderer frames at their recorded positions on the user's wallpaper."""
from pathlib import Path
import json
from PIL import Image

root = Path('target/motion')
paper = Image.open('assets/home/wave.png').convert('RGB')
timeline = json.loads((root / 'timeline.json').read_text())
frames = []
for i, layers in enumerate(timeline):
    frame = paper.copy()
    for name, x, y in layers:
        with Image.open(root / name) as layer:
            frame.paste(layer, (x, y), layer)
    frame.thumbnail((1000, 640), Image.Resampling.LANCZOS)
    frames.append(frame)
    if i in (35, 85, 136, 190, 226):
        frame.save(f'evidence/motion-{i}.png')
frames[0].save('evidence/interaction.webp', save_all=True, append_images=frames[1:],
               loop=0, quality=90, method=3, duration=[17,16,17]*(len(frames)//3))
