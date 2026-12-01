"""Blender: blender -b --python tools/build_square_annex.py -- --project .
Furniture and residence in Godot world coordinates, batched by material.
"""
import json
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from build_campus_3d import box, building, clear, window, save, out, zones

clear()
building(14, -7, 8, 6, 'stone')
for x in (11.4, 14, 16.6):
    window(x, 4.65, -6.91, 1.8, 1.45)
box('Construction fence', (14, .61, -5.9), (7.9, .10, .13), 'oak', True)
for x in (10.2, 12.1, 14, 15.9, 17.8):
    box('Barrier foot', (x, .08, -5.9), (.46, .16, .45), 'stone')
    box('Barrier upright', (x, .54, -5.9), (.075, 1.02, .075), 'metal')
for y in (.42, .93):
    box('Worksite rail', (14, y, -5.9), (7.8, .13, .12), 'paper')
    for i in range(16):
        box('Safety stripe', (10.35 + i*.48, y, -5.83), (.23, .13, .012), 'red')
for x in (2.9, 4.5):
    box('Noticeboard leg', (x, .95, 10), (.09, 1.90, .12), 'wood')
box('Noticeboard frame', (3.7, 1.40, 10), (1.86, 1.10, .14), 'wood', True)
box('Cork', (3.7, 1.40, 10.08), (1.70, .97, .025), 'oak')
for x in (3.25,3.70,4.15):
    box('Mission card', (x,1.34,10.11), (.32,.44,.012),'paper')
    box('Pin', (x,1.52,10.123), (.04,.04,.012),'red')
    for i in range(3):
        box('Ink', (x,1.41-i*.06,10.123),(.22-i*.035,.012,.005),'metal')
save('square_annex', [
    {'text':'MISSIONS DU JOUR','position':[3.7,1.77,10.13],'size':.0029},
    {'text':'INTERNAT','position':[14,3.25,-6.73],'size':.008},
    {'text':'EN TRAVAUX','position':[14,1.30,-5.78],'size':.005}
], {'daily_board':[3.7,0,11.1]})
(out/'square_annex.json').write_text(json.dumps(zones['square_annex'],ensure_ascii=False,indent=2)+'\n')
