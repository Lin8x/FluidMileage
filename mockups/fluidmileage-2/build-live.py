# Makes one file you can open in a browser, where real location and address search work.
import re, pathlib
d = pathlib.Path(__file__).parent; h = (d / 'index.html').read_text()
h = h.replace('<link rel="stylesheet" href="styles.css">', '<style>' + (d / 'styles.css').read_text() + '</style>')
h = re.sub(r'<script src="(\w+\.js)"></script>', lambda m: '<script>' + (d / m[1]).read_text() + '</script>', h)
(d / 'FluidMileage-real-location.html').write_text(h)
