# Rebuilds the Nawala marks and lockups.
# Usage: python build_logo.py <path to node_modules/@fontsource> <output dir>
# Needs @fontsource/source-serif-4, @fontsource/noto-sans-javanese and
# @fontsource/ibm-plex-mono installed; their latin/javanese subsets are
# embedded in the lockups so the SVGs render the same everywhere.
import base64, os, sys, math
F = sys.argv[1]; OUT = sys.argv[2]
os.makedirs(OUT, exist_ok=True)
def b64(p): return base64.b64encode(open(os.path.join(F, p),'rb').read()).decode()
INK, ACC, BG, SURF, GOLD = "#1E2433", "#1F4E79", "#F7F3EA", "#FFFDF8", "#B8893B"

def kawung(cx, cy, s, petal, line, center):
    """Four kawung petals around a centre point; s is the half size."""
    d = s * 0.45          # petal centre offset along each diagonal
    rx, ry = s * 0.53, s * 0.31
    parts = []
    for ang, (dx, dy) in ((45, (1, 1)), (-45, (1, -1)), (45, (-1, -1)), (-45, (-1, 1))):
        px, py = cx + dx * d, cy + dy * d
        parts.append(f'<ellipse cx="{px:.2f}" cy="{py:.2f}" rx="{rx:.2f}" ry="{ry:.2f}" transform="rotate({ang} {px:.2f} {py:.2f})" fill="{petal}"/>')
        # the seed line that every kawung petal carries
        l = rx * 0.55
        ux, uy = math.cos(math.radians(ang)), math.sin(math.radians(ang))
        parts.append(f'<line x1="{px-ux*l:.2f}" y1="{py-uy*l:.2f}" x2="{px+ux*l:.2f}" y2="{py+uy*l:.2f}" stroke="{line}" stroke-width="{s*0.045:.2f}" stroke-linecap="round"/>')
    c = s * 0.12
    parts.append(f'<rect x="{cx-c:.2f}" y="{cy-c:.2f}" width="{2*c:.2f}" height="{2*c:.2f}" transform="rotate(45 {cx:.2f} {cy:.2f})" fill="{center}"/>')
    return "\n  ".join(parts)

def tile(size, bg, petal, line, center, radius):
    s = size * 0.40
    return f'<rect width="{size}" height="{size}" rx="{radius}" fill="{bg}"/>\n  ' + kawung(size/2, size/2, s, petal, line, center)

def svg(w, h, body, title, defs=""):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-label="{title}">\n  <title>{title}</title>\n  {defs}{body}\n</svg>\n'

open(f"{OUT}/mark.svg","w",encoding="utf-8").write(svg(64,64,tile(64,ACC,BG,ACC,GOLD,4),"Nawala"))
open(f"{OUT}/mark-light.svg","w",encoding="utf-8").write(svg(64,64,f'<rect width="64" height="64" rx="4" fill="{SURF}"/>\n  '+kawung(32,32,25.6,ACC,SURF,GOLD),"Nawala"))
open(f"{OUT}/app-icon.svg","w",encoding="utf-8").write(svg(512,512,tile(512,ACC,BG,ACC,GOLD,0),"Nawala"))

fonts = f'''<defs><style>
    @font-face {{ font-family: "NawalaSerif"; font-weight: 600; src: url(data:font/woff2;base64,{b64("source-serif-4/files/source-serif-4-latin-600-normal.woff2")}) format("woff2"); }}
    @font-face {{ font-family: "NawalaJawa"; font-weight: 500; src: url(data:font/woff2;base64,{b64("noto-sans-javanese/files/noto-sans-javanese-javanese-500-normal.woff2")}) format("woff2"); }}
    @font-face {{ font-family: "NawalaMono"; font-weight: 500; src: url(data:font/woff2;base64,{b64("ibm-plex-mono/files/ibm-plex-mono-latin-500-normal.woff2")}) format("woff2"); }}
  </style></defs>
  '''
def lockup(bgfill, textc, sub, w=560, h=160):
    m = 112
    body = (f'<rect width="{w}" height="{h}" fill="{bgfill}"/>\n  ' if bgfill else '') + \
        f'<g transform="translate(24 24)">{tile(m,ACC,BG,ACC,GOLD,6)}</g>\n  ' + \
        f'<text x="160" y="62" font-family="NawalaMono, IBM Plex Mono, monospace" font-weight="500" font-size="12" letter-spacing="2.4" fill="{sub}">NUSANTARA SCRIPT ENGINE</text>\n  ' + \
        f'<text x="157" y="112" font-family="NawalaSerif, Source Serif 4, Georgia, serif" font-weight="600" font-size="54" fill="{textc}">Nawala</text>\n  ' + \
        f'<text x="352" y="112" font-family="NawalaJawa, Noto Sans Javanese, sans-serif" font-weight="500" font-size="40" fill="{ACC if not bgfill or bgfill!=INK else BG}">\uA9A4\uA9AE\uA9AD</text>\n  ' + \
        f'<line x1="160" y1="128" x2="536" y2="128" stroke="{sub}" stroke-opacity="0.35" stroke-width="1"/>'
    return svg(w,h,body,"Nawala, Nusantara Script Engine",fonts)
open(f"{OUT}/lockup.svg","w",encoding="utf-8").write(lockup(None, INK, "#5A6070"))
open(f"{OUT}/lockup-dark.svg","w",encoding="utf-8").write(lockup(INK, BG, "#C9C2B2"))
print("ok", {f: os.path.getsize(f"{OUT}/{f}") for f in os.listdir(OUT)})
