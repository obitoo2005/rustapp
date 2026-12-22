"""Original vector artwork for Island. Run only in the hosted packaging job."""
from pathlib import Path
from io import BytesIO
import re
import json
import resvg_py
from PIL import Image

out = Path("assets/rendered")
out.mkdir(parents=True, exist_ok=True)
blue = "20c5ff 0054f4"
silver = "ffffff e0e4ed"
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
    # A continuous-corner mask and a common warm key light. Shell folders
    # and the bin keep their silhouettes instead of wearing an extra tile.
    mask="M32 1 C47 1 53 1 58 6 C63 11 63 17 63 32 C63 47 63 53 58 58 C53 63 47 63 32 63 C17 63 11 63 6 58 C1 53 1 47 1 32 C1 17 1 11 6 6 C11 1 17 1 32 1Z"
    free=name in ("Downloads","Recycle Bin")
    # Highlight the upper contour of each opaque symbol and darken its foot.
    # Colours stay local to a symbol, even on multicolour artwork.
    stops = {}
    def pigment(m):
        c=m.group(1)
        if c=="ffffff":
            return 'fill="url(#porcelain)"'
        rgb=[int(c[i:i+2],16) for i in (0,2,4)]
        hi=''.join(f'{round(n*.8+51):02x}' for n in rgb)
        lo=''.join(f'{round(n*.83):02x}' for n in rgb)
        stops[c]=f'<linearGradient id="p{c}" x2=".18" y2="1"><stop stop-color="#{hi}"/><stop offset=".44" stop-color="#{c}"/><stop offset="1" stop-color="#{lo}"/></linearGradient>'
        return f'fill="url(#p{c})"'
    glyph=re.sub('fill="#([0-9a-f]{6})"',pigment,glyph) if not free else glyph
    body = glyph if free else f"""
    <g clip-path="url(#bounds)">
    <path d="{mask}" fill="url(#g)"/>
    <path d="{mask}" fill="url(#light)"/>
    <g transform="translate(0 1.6)" opacity=".26" filter="url(#shade)">{glyph}</g>
    {glyph}
    <path d="{mask}" fill="url(#shine)" stroke="url(#lip)" stroke-width="2.3"/>
    </g>"""
    svg=f"""<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 64 64">
    <defs>
      {''.join(stops.values())}
      <linearGradient id="porcelain" x2=".1" y2="1"><stop stop-color="white"/><stop offset=".58" stop-color="#fcfdff"/><stop offset="1" stop-color="#d9e6f6"/></linearGradient>
      <clipPath id="bounds"><path d="{mask}"/></clipPath>
      <linearGradient id="g" x1="0" y1="0" x2=".16" y2="1"><stop stop-color="#{a}"/><stop offset="1" stop-color="#{b}"/></linearGradient>
      <radialGradient id="light" cx=".23" cy=".04" r=".85"><stop stop-color="white" stop-opacity=".25"/><stop offset="1" stop-color="white" stop-opacity="0"/></radialGradient>
      <linearGradient id="lip" x2="0" y2="1"><stop stop-color="white" stop-opacity=".67"/><stop offset=".5" stop-color="white" stop-opacity=".1"/><stop offset="1" stop-color="#16203e" stop-opacity=".17"/></linearGradient>
      <linearGradient id="shine" x2=".3" y2="1"><stop stop-color="white" stop-opacity=".14"/><stop offset=".54" stop-color="white" stop-opacity="0"/><stop offset="1" stop-color="#003466" stop-opacity=".075"/></linearGradient>
      <linearGradient id="folder" x2="0" y2="1"><stop stop-color="#b8ebff"/><stop offset="1" stop-color="#3eaff8"/></linearGradient>
      <linearGradient id="bin"><stop stop-color="white" stop-opacity=".65"/><stop offset=".22" stop-color="white" stop-opacity=".2"/><stop offset=".78" stop-color="#e8f6ff" stop-opacity=".4"/><stop offset="1" stop-color="white" stop-opacity=".7"/></linearGradient>
      <filter id="shade"><feColorMatrix type="matrix" values="0 0 0 0 0  0 0 0 0 .09  0 0 0 0 .2  0 0 0 1 0"/><feGaussianBlur stdDeviation="1.3"/></filter>
    </defs>{body}</svg>"""
    key=f"{len(icons):02d}"
    icons.append(name)
    (out/f"{key}.svg").write_text(svg,encoding="utf-8")
    png=resvg_py.svg_to_bytes(svg_string=svg)
    img=Image.open(BytesIO(png)).convert("RGBA")
    assert img.size==(256,256) and img.getpixel((0,0))[3]==0
    if name=="Calendar":
        img.save(out/"calendar-face.png")
        # Standalone exports need a legible glyph when the shell supplies no date.
        dated=svg.replace('</svg>',line("M25 32L33 26V54","1b202c",4)+'</svg>')
        (out/f"{key}.svg").write_text(dated,encoding="utf-8")
        img=Image.open(BytesIO(resvg_py.svg_to_bytes(svg_string=dated))).convert("RGBA")
    img.save(out/f"{key}.ico",sizes=[(n,n) for n in (16,24,32,48,64,128,256)])
    img.resize((128,128), Image.Resampling.LANCZOS).save(out/f"{key}.png")

panes=path("M12 15L29 13V30H12ZM33 12L53 10V30H33ZM12 34H29V51L12 49ZM33 34H53V54L33 52Z")
icon("Windows","18baff 0266e0",rect(16,16,14.8,14.8,.65)+rect(33,16,14.8,14.8,.65)+rect(16,33,14.8,14.8,.65)+rect(33,33,14.8,14.8,.65))
icon("Explorer","ffbf3c ff9300",path("M0 14H24Q27 14 30 19H64V64H0Z","ffe7ae")+rect(1,20,63,44,5,"ffdc83")+rect(16,43,32,24,5,"328aca")+rect(22,51,20,16,2,"9ed7fa"))
icon("Edge",silver,path("M7 33C6 6 45 -4 56 24C62 41 38 47 29 33C48 37 41 15 25 22Q13 24 7 33Z","00b5a5")+path("M8 30C14 18 32 19 38 28C16 18 16 57 54 40C44 65 3 59 8 30Z","096acf")+path("M15 16Q30 1 48 15C61 25 58 40 42 41C57 33 41 11 15 16","52d891"))
icon("Chrome",silver,dot(32,32,24,"e94137")+path("M11 20L31 53Q45 59 54 41L55 23H31Z","ffbc00")+path("M11 20L33 57Q0 55 11 20","12b36a")+dot(32,32,13)+dot(32,32,10,"1778ff"))
icon("Firefox","4e147c 180735",dot(32,34,19,"8336ff")+path("M15 13L24 22L35 19L27 29C17 28 19 46 35 43C55 39 31 18 37 7C77 42 36 72 14 48Q2 33 15 13","ff6d17")+path("M38 7Q59 18 54 36Q51 23 38 22","ffce29"))
icon("Brave",silver,path("M9 21L16 10H48L55 21L48 45L32 56L16 45Z","ff4c0c")+line("M20 23L28 26L27 33L32 37L37 33L36 26L44 23M26 42L32 40L38 42"))
icon("Opera","ff3050 c10019",ring(32,32,18,white,8)+ring(36,32,15,"ffb2be",2))
icon("Store",blue,ring(32,21,11)+rect(12,21,40,32,4)+''.join(rect(22+11*(i%2),27+11*(i//2),9,9,0,c) for i,c in enumerate(["ff593e","76bd14","119aff","ffbc00"])))
icon("Outlook","47cfff 0075dc",rect(9,17,46,31,4)+line("M10 19L30 35Q32 36 34 35L54 19M10 47L25 32M54 47L39 32","258fe1",1.8))
icon("Teams",silver,dot(34,17,9,"7379e5")+dot(49,21,6,"5449bc")+rect(39,30,19,18,7,"7368d6")+rect(22,28,23,26,8,"8076ed")+rect(6,22,28,26,4,"5141be")+line("M13 29H27M20 29V42",white,3.6))
icon("Phone Link","30bdf7 0058bb",rect(19,11,38,37,5,"0f5aba")+rect(21,13,34,32,4,"51bbfe")+rect(8,22,23,34,5,"055392")+rect(10,24,19,30,4,"2396f0")+line("M16 26H22","95e9ff",1.5)+dot(19,50,1.8))
icon("Calendar","ffffff f5f5f7",rect(0,0,64,19,2,"ff4e41"))
icon("People","eceef1 a3a4aa",dot(32,32,24,"999aa1")+dot(32,25,10)+path("M14 48Q17 37 32 37Q47 37 50 48Q32 65 14 48","ffffff"))
icon("To Do",silver,line("M13 32L26 45L51 19","007aee",10))
icon("Notepad","ffffff f5f5f5",rect(0,0,64,18,1,"ffcc31")+"".join(line(f"M4 {y}H60","c5c9cb",1) for y in [26,36,46,56])+"".join(dot(x,10,2.2,"fff4ce") for x in range(12,56,8)))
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
icon("Photos","44bdf9 b1ebff",dot(18,18,7,"ffdb6e")+path("M-1 50L20 27L51 58H66V66H0","69a64b")+path("M14 64L45 25L67 49V66","307e4d")+path("M-1 50L19 31L31 44L14 64H0","88bc4c"))
icon("Camera",silver,rect(8,19,48,32,6,"525563")+rect(22,13,20,10,4,"525563")+dot(32,35,13)+dot(32,35,10,"047bef")+dot(48,25,2))
icon("Paint",blue,path("M42 53Q28 55 31 43Q32 37 24 42C5 53 1 14 29 9C58 5 64 37 46 41Q50 49 42 53")+''.join(dot(16+i*8,y,4,c) for i,(y,c) in enumerate([(31,"137bff"),(21,"10ba7c"),(17,"fbc900"),(20,"ff4454"),(30,"9a35ec")])))
icon("Snipping Tool",silver,line("M12 22V13H20M29 13H38M47 13H53V21M12 31V39H20","ff6316",3)+ring(31,47,6,"0674fb")+ring(48,45,6,"0674fb")+line("M34 42L47 25M45 40L30 26","0674fb",3))
icon("Media Player","414763 0d1023",ring(32,32,22,"ff8c14",5)+line("M53 28A22 22 0 0 1 17 48","bc44ff",5)+play)
icon("Music","ff6470 e40028",dot(21,45,8)+dot(43,40,8)+path("M25 46V17L47 12V40H43V22L29 25V46"))
icon("Recorder",silver,rect(25,10,14,28,7,"ff3245")+line("M18 30Q18 45 32 45Q46 45 46 30M32 45V54M24 54H40","ff253a",3))
icon("Maps","89d373 37a247",path("M-4 49L36 13L66 39V67H0","c8b7a7")+line("M1 37L64 50","ffbe42",10)+line("M25 0L13 62M47 1L39 64M4 17L61 30",white,3)+path("M23 1L37 1L31 64H15","408ee3")+dot(32,35,18)+dot(32,35,16,"1775de")+path("M32 22L41 47L32 42L23 47Z"))
icon("Settings","c8cbd0 6b6e72",spin(rect(29,6,6,10,1.2),10)+ring(32,32,18,white,6)+ring(32,32,10,white,2.5)+spin(line("M32 14V21",white,2.5),5))
icon("Clock","4d5561 14181f",dot(32,32,27)+spin(line("M32 9V12",ink,1.2),12)+line("M20 24L32 32L44 19",ink,3)+line("M32 27V52","ff6f22",1.6)+dot(32,32,2.5,"ff8624"))
icon("Calculator","a4aabe 42495c",rect(14,11,36,13,3,"37d3ff")+''.join(dot(x,y,4,"ffba1e" if x==45 else white) for x in [19,32,45] for y in [34,46]))
icon("Weather","0083f8 5dc6fa",dot(23,24,14,"ffbd18")+dot(39,33,13)+dot(25,38,10)+rect(16,33,40,16,8))
icon("Sticky Notes",silver,rect(5,6,54,16,6,"ffcd09")+line("M7 33H57M7 45H57","b7bbc4",1))
icon("Terminal","454b57 070809",line("M14 19L26 30L14 41M32 42H49"))
icon("Security",blue,path("M32 9L52 17Q52 45 32 55Q12 45 12 17","afecff")+path("M32 9L52 17Q52 45 32 55","51c4ff"))
icon("Task Manager",blue,line("M6 36H14L19 30L24 37L32 16L41 49L46 33L50 37H58",white,3))
icon("This PC",blue,rect(10,13,44,32,3)+rect(13,16,38,26,1,"3ccdff")+line("M32 45V52M22 52H42",white,3))
icon("Network",blue,ring(32,32,22)+line("M11 32H53M32 11V53M15 20Q32 27 49 20M15 44Q32 37 49 44M32 10Q9 32 32 54Q55 32 32 10",white,2))
icon("Documents",silver,rect(15,9,34,46,4,"abbccc")+rect(16,10,32,44,3)+line("M22 24H34M22 31H41M22 38H41M22 45H32","45b2ff",2))
icon("Downloads",blue,path("M3 17Q3 12 8 12H24L29 17H57Q61 17 61 22V52H3Z","268fd6")+rect(5,20,54,31,3,"d4f1ff")+'<rect x="2" y="23" width="60" height="33" rx="4" fill="url(#folder)"/>'+path("M29 29H35V40H42L32 50L22 40H29Z","288bd4"))
icon("Pictures",blue,dot(45,19,7)+path("M8 49L23 25L35 40L43 33L56 49","cceeff"))
icon("Videos","e163ff 6e00df",play)
icon("Control Panel",silver,line("M12 18H52M12 32H52M12 46H52","0077ee",3)+''.join(dot(x,y,6,"0077ee")+dot(x,y,3) for x,y in [(41,18),(30,32),(22,46)]))
icon("Recycle Bin",silver,'<path d="M6 10L13 54C15 61 49 61 51 54L58 10" fill="url(#bin)" stroke="#d1deed" stroke-width="1.5"/><ellipse cx="32" cy="10" rx="26" ry="6" fill="#536275" fill-opacity=".55" stroke="#eef8ff" stroke-width="1.4"/><ellipse cx="32" cy="53" rx="18" ry="4" fill="#e3ebfa" fill-opacity=".42"/>'+spin(line("M24 28L28 22H34L39 29M39 29V23M39 29H33","d8e1e8",2.1),3))
assert len(icons)==len(set(icons))==48
(out/"icons.json").write_text(json.dumps(icons))
