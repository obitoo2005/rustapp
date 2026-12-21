"""Original vector artwork for Island. Run only in the hosted packaging job."""
from pathlib import Path
from io import BytesIO
from math import cos, sin, pi
import json
import resvg_py
from PIL import Image
import numpy as np

out = Path("assets/rendered")
out.mkdir(parents=True, exist_ok=True)
blue = "20c5ff 0054f4"
silver = "ffffff c9ced8"
ink = "333c52"
white = "ffffff"
icons = []

def path(d, fill=white):
    return f'<path fill="#{fill}" d="{d}"/>'

def line(d, stroke=white, width=4):
    return f'<path fill="none" stroke-linecap="round" stroke-linejoin="round" stroke="#{stroke}" stroke-width="{width}" d="{d}"/>'

def rect(x,y,w,h,r,fill=white):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="#{fill}"/>'

def dot(x,y,r,fill=white):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="#{fill}"/>'

def ring(x,y,r,c=white,w=3):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="none" stroke="#{c}" stroke-width="{w}"/>'

def spin(shape,n):
    return ''.join(f'<g transform="rotate({i*360/n} 32 32)">{shape}</g>' for i in range(n))

def icon(name,colors,glyph):
    a,b=colors.split()
    svg=f'''<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 64 64">
<defs><linearGradient id="g" x2=".35" y2="1"><stop stop-color="#{a}"/><stop offset="1" stop-color="#{b}"/></linearGradient></defs>
<rect x="1" y="1" width="62" height="62" rx="15" fill="url(#g)"/>
{glyph}</svg>'''
    key=f"{len(icons):02d}"
    icons.append(name)
    (out/f"{key}.svg").write_text(svg,encoding="utf-8")
    png=resvg_py.svg_to_bytes(svg_string=svg)
    img=Image.open(BytesIO(png)).convert("RGBA")
    assert img.size==(256,256) and img.getpixel((0,0))[3]==0
    img.save(out/f"{key}.ico",sizes=[(n,n) for n in (16,24,32,48,64,128,256)])
    img.resize((128,128), Image.Resampling.LANCZOS).save(out/f"{key}.png")

panes=path("M12 15L29 13V30H12ZM33 12L53 10V30H33ZM12 34H29V51L12 49ZM33 34H53V54L33 52Z")
icon("Windows",blue,panes)
icon("Explorer",silver,path("M8 14H27L33 20H56V49H8Z","ee9414")+rect(8,23,48,29,4,"ffca31")+rect(18,38,28,14,3,"008bf9")+rect(24,43,16,9,2,"155ab0"))
icon("Edge",silver,path("M8 33C9 2 51 0 56 28C60 48 30 40 29 32C47 33 36 14 21 24Z","00bba3")+path("M9 30Q22 15 37 29C15 24 21 53 53 41C38 69 4 53 9 30","0069c8"))
icon("Chrome",silver,dot(32,32,24,"e94137")+path("M11 20L31 53Q45 59 54 41L55 23H31Z","ffbc00")+path("M11 20L33 57Q0 55 11 20","12b36a")+dot(32,32,13)+dot(32,32,10,"1778ff"))
icon("Firefox","4e147c 180735",dot(32,34,19,"8336ff")+path("M15 13L24 22L35 19L27 29C17 28 19 46 35 43C55 39 31 18 37 7C77 42 36 72 14 48Q2 33 15 13","ff6d17")+path("M38 7Q59 18 54 36Q51 23 38 22","ffce29"))
icon("Brave",silver,path("M9 21L16 10H48L55 21L48 45L32 56L16 45Z","ff4c0c")+line("M20 23L28 26L27 33L32 37L37 33L36 26L44 23M26 42L32 40L38 42"))
icon("Opera","ff3050 c10019",ring(32,32,18,white,8)+ring(36,32,15,"ffb2be",2))
icon("Store",blue,ring(32,21,11)+rect(12,21,40,32,4)+''.join(rect(22+11*(i%2),27+11*(i//2),9,9,0,c) for i,c in enumerate(["ff593e","76bd14","119aff","ffbc00"])))
icon("Outlook",blue,rect(23,13,31,37,3,"94d6ff")+path("M20 28L38 40L56 28V51H20","0369d0")+rect(7,21,29,27,4,"0053ba")+ring(21,34,8))
icon("Teams","9072ff 3d2bc3",dot(34,18,8)+dot(49,22,6,"c2bfff")+rect(39,31,18,16,6,"acaaff")+rect(22,29,22,24,7,"dedfff")+rect(6,23,26,24,3,"5141dd")+line("M13 29H25M19 29V41",white,3))
icon("Phone Link",blue,rect(19,14,34,32,3)+rect(22,17,28,26,2,"008bf9")+rect(10,25,18,30,3)+rect(12,28,14,21,1,"2abcff"))
icon("Calendar",silver,rect(9,10,46,12,4,"ff3646")+line("M26 34L33 29V50",ink,5))
icon("People",blue,dot(23,23,9)+dot(43,24,7,"c6e6ff")+rect(29,35,26,14,6,"c6e6ff")+rect(8,34,30,17,8))
icon("To Do",silver,line("M13 32L26 45L51 19","007aee",10))
icon("Notepad","79f5ff 0dc2fc",''.join(line(f"M{x} 7V13","006fc1") for x in range(14,56,9))+line("M14 25H50M14 35H50M14 45H40","006fc1"))
icon("OneDrive",silver,dot(35,28,15,"0056c8")+dot(22,34,12,"0e83fb")+rect(9,32,47,15,8,"0bb4ff"))
for name,colors,shade,d in [
    ("Word","31baff 0042bd","064ec7","M10 25L15 42L21 27L27 42L32 25"),
    ("Excel","23d575 006d39","087443","M14 25L28 42M28 25L14 42"),
    ("PowerPoint","ff9d53 d83218","cd3611","M16 43V24H23Q35 30 23 35H16"),
    ("OneNote","df6bff 6804bd","7611af","M14 43V24L28 43V24")]:
    icon(name,colors,rect(23,12,31,40,4,colors.split()[0])+rect(23,32,31,20,3,shade)+rect(5,18,32,31,4,shade)+line(d,white,3.6))
icon("Designer","e45cff 7500d7",path("M20 36L49 9Q54 7 53 12L31 42ZM18 38Q30 39 27 49Q20 56 9 52Q15 49 18 38"))
icon("Copilot",silver,line("M12 38L21 17H36L44 35","0098d9",10)+line("M20 35L27 48H43L52 26","fa7c09",10)+line("M28 47L36 24H50","9838f8",9))
play=path("M25 20L45 32L25 44Z")
icon("Clipchamp","be90ff 7133ea",rect(11,23,42,30,5,"996aff")+play+line("M11 18L51 10",white,7)+line("M18 13L23 19M32 10L37 16","7944df",3))
icon("Xbox","25d631 008b00",dot(32,32,23)+path("M13 16Q26 13 32 21Q42 12 51 16L37 28Q51 41 49 50L32 34L15 50Q14 42 27 28Z","089721"))
icon("Photos",silver,''.join(dot(32+15*cos(i*pi/4),32+15*sin(i*pi/4),9,c) for i,c in enumerate(["47c947","05b4bd","3573f5","ab41d9","f22c6e","ff5736","ffaf08","b2d32a"]))+dot(32,32,6))
icon("Camera",silver,rect(8,19,48,32,6,"525563")+rect(22,13,20,10,4,"525563")+dot(32,35,13)+dot(32,35,10,"047bef")+dot(48,25,2))
icon("Paint",blue,path("M42 53Q28 55 31 43Q32 37 24 42C5 53 1 14 29 9C58 5 64 37 46 41Q50 49 42 53")+''.join(dot(16+i*8,y,4,c) for i,(y,c) in enumerate([(31,"137bff"),(21,"10ba7c"),(17,"fbc900"),(20,"ff4454"),(30,"9a35ec")])))
icon("Snipping Tool",silver,line("M12 22V13H20M29 13H38M47 13H53V21M12 31V39H20","ff6316",3)+ring(31,47,6,"0674fb")+ring(48,45,6,"0674fb")+line("M34 42L47 25M45 40L30 26","0674fb",3))
icon("Media Player","414763 0d1023",ring(32,32,22,"ff8c14",5)+line("M53 28A22 22 0 0 1 17 48","bc44ff",5)+play)
icon("Music","ff6470 e40028",dot(21,45,8)+dot(43,40,8)+path("M25 46V17L47 12V40H43V22L29 25V46"))
icon("Recorder",silver,rect(25,10,14,28,7,"ff3245")+line("M18 30Q18 45 32 45Q46 45 46 30M32 45V54M24 54H40","ff253a",3))
icon("Maps","4bd9ae 0cafd5",path("M1 27L51 60L58 51L5 15","ffb81d")+line("M20 4L27 57M49 4L43 39",white,5)+dot(26,41,15)+dot(26,41,13,"0077ff")+path("M26 31L33 49L26 45L19 49Z"))
icon("Settings","abb4c2 454951",spin(rect(28,8,8,12,1),8)+ring(32,32,15,white,8))
icon("Clock",silver,dot(32,32,24)+line("M18 20L32 32L45 20",ink,3)+line("M32 32V52","ff393e",2))
icon("Calculator","a4aabe 42495c",rect(14,11,36,13,3,"37d3ff")+''.join(dot(x,y,4,"ffba1e" if x==45 else white) for x in [19,32,45] for y in [34,46]))
icon("Weather",blue,dot(25,25,13,"ffbb13")+dot(39,34,12)+rect(17,33,40,15,8))
icon("Sticky Notes",silver,rect(5,6,54,16,6,"ffcd09")+line("M7 33H57M7 45H57","b7bbc4",1))
icon("Terminal","454b57 070809",line("M14 19L26 30L14 41M32 42H49"))
icon("Security",blue,path("M32 9L52 17Q52 45 32 55Q12 45 12 17","afecff")+path("M32 9L52 17Q52 45 32 55","51c4ff"))
icon("Task Manager",blue,line("M6 36H14L19 30L24 37L32 16L41 49L46 33L50 37H58",white,3))
icon("This PC",blue,rect(10,13,44,32,3)+rect(13,16,38,26,1,"3ccdff")+line("M32 45V52M22 52H42",white,3))
icon("Network",blue,ring(32,32,22)+line("M11 32H53M32 11V53M15 20Q32 27 49 20M15 44Q32 37 49 44M32 10Q9 32 32 54Q55 32 32 10",white,2))
icon("Documents",silver,rect(15,9,34,46,4,"abbccc")+rect(16,10,32,44,3)+line("M22 24H34M22 31H41M22 38H41M22 45H32","45b2ff",2))
icon("Downloads","28ed67 009d27",line("M32 15V48M17 34L32 49L47 34"))
icon("Pictures",blue,dot(45,19,7)+path("M8 49L23 25L35 40L43 33L56 49","cceeff"))
icon("Videos","e163ff 6e00df",play)
icon("Control Panel",silver,line("M12 18H52M12 32H52M12 46H52","0077ee",3)+''.join(dot(x,y,6,"0077ee")+dot(x,y,3) for x,y in [(41,18),(30,32),(22,46)]))
icon("Recycle Bin",silver,spin(line("M20 25L26 16L34 16L39 24M39 24L39 17M39 24H32","0079e8",3),3))
assert len(icons)==len(set(icons))==48
(out/"icons.json").write_text(json.dumps(icons))

# Procedural wallpapers. Each band has its own edge light and cast shadow.
w,h=3200,2000
x=np.linspace(0,1,w,dtype=np.float32)[None,:]
for theme in ("wave","coast"):
    img=Image.new("RGB",(w,h))
    for row in range(h):
        y=row/h
        def rgb(c):
            return np.array(list(bytes.fromhex(c)),dtype=np.float32)
        def mix(a,b,t):
            return a+(b-a)*np.clip(t,0,1).reshape(-1,1)
        if theme=="wave":
            c=mix(rgb("edb875"),rgb("605962"),x+y*.25)
            for i,(base,c1,c2) in enumerate([(0.00,"624338","fff5ea"),(.07,"edc8ac","ece7ec"),(.31,"3c354d","a3b7dc"),(.67,"5e7b9d","eee5df")]):
                edge=base+(1-y**(.64+i*.18))*(1-base)-.13*np.sin(pi*y)*(1-i*.17)
                d=x-edge
                c=mix(c,rgb("fffaf2"),np.exp(-abs(d)*13))
                layer=mix(rgb(c1),rgb(c2),d*2.4+(1-y)*.22)
                layer=mix(layer,rgb("fffdf8"),np.exp(-abs(d)*250)*.87)
                c=mix(c,layer,d*1800)
        else:
            c=mix(rgb("575a94"),rgb("ffb181"),x*0+y*1.88)
            r=np.sqrt(((x-.69)*1.6)**2+(y-.43)**2)
            c=mix(c,rgb("fff0b6"),.55*np.exp(-r*8)+(r<.043))
            if y>.54:
                c=mix(rgb("db9a85"),rgb("17385a"),x*0+(y-.54)*2.15)
                c+=np.sin(680*y+12*np.sin(9*x+67*y)).reshape(-1,1)*4
                c=mix(c,rgb("ffde98"),np.exp(-abs(x-.69)*23)*(.55+.35*np.sin(y*540)))
            for i,color in enumerate(["876f86","55517c","363656","1d233d"]):
                horizon=.53+i*.112-(.39+i*.03)*np.maximum(0,1-x*(1.7+i*.14))+.036*np.sin(x*15+i)+.004*np.sin(x*97+3*i)
                c=mix(c,rgb(color),(y-horizon)*900)
        img.paste(Image.fromarray(np.clip(c,0,255).astype("uint8")[None,:,:]),(0,row))
    img.save(out/f"{theme}.jpg",quality=94,subsampling=0)
