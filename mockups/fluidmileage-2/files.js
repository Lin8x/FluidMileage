// Reading and writing real spreadsheet files (.xlsx, .ods) with no library. window.Files.
(function () {
  const enc = new TextEncoder(), x = s => String(s ?? '').replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c])).replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f]/g, '');
  const table = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; });
  const crc = b => { let c = ~0; for (const v of b) c = table[(c ^ v) & 255] ^ (c >>> 8); return ~c >>> 0; };
  function zip(files) {
    const out = [], dir = []; let at = 0, n = 0;
    const head = (sig, more) => { const d = new DataView(new ArrayBuffer(more)); d.setUint32(0, sig, true); return d; };
    for (const [name, text] of files) { const nm = enc.encode(name), b = enc.encode(text), c = crc(b);
      const h = head(0x04034b50, 30); h.setUint16(4, 20, true); h.setUint16(12, 0x5c21, true); h.setUint32(14, c, true); h.setUint32(18, b.length, true); h.setUint32(22, b.length, true); h.setUint16(26, nm.length, true); out.push(h, nm, b);
      const e = head(0x02014b50, 46); e.setUint16(4, 20, true); e.setUint16(6, 20, true); e.setUint16(14, 0x5c21, true); e.setUint32(16, c, true); e.setUint32(20, b.length, true); e.setUint32(24, b.length, true); e.setUint16(28, nm.length, true); e.setUint32(42, at, true); dir.push(e, nm); at += 30 + nm.length + b.length; n++; }
    const size = dir.reduce((s, p) => s + p.byteLength, 0), end = head(0x06054b50, 22); end.setUint16(8, n, true); end.setUint16(10, n, true); end.setUint32(12, size, true); end.setUint32(16, at, true);
    return new Blob([...out, ...dir, end]);
  }
  const col = i => { let s = ''; for (i++; i; i = Math.floor((i - 1) / 26)) s = String.fromCharCode(65 + (i - 1) % 26) + s; return s; };
  const XML = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n';
  function xlsx(cols, rows, sheet = 'FluidMileage') {
    const cell = (v, r, c, st) => typeof v === 'number' && isFinite(v) ? `<c r="${col(c)}${r}"><v>${v}</v></c>` : `<c r="${col(c)}${r}" t="inlineStr"${st ? ' s="1"' : ''}><is><t xml:space="preserve">${x(v)}</t></is></c>`;
    const wide = cols.map((c, i) => Math.min(44, Math.max(String(c).length, ...rows.slice(0, 200).map(r => String(r[i] ?? '').length)) + 2));
    return zip([['[Content_Types].xml', XML + '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/></Types>'],
      ['_rels/.rels', XML + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>'],
      ['xl/workbook.xml', XML + `<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="${x(sheet)}" sheetId="1" r:id="rId1"/></sheets></workbook>`],
      ['xl/_rels/workbook.xml.rels', XML + '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>'],
      ['xl/styles.xml', XML + '<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs><cellXfs count="2"><xf xfId="0"/><xf xfId="0" fontId="1" applyFont="1"/></cellXfs></styleSheet>'],
      ['xl/worksheets/sheet1.xml', XML + `<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><cols>${wide.map((w, i) => `<col min="${i + 1}" max="${i + 1}" width="${w}" customWidth="1"/>`).join('')}</cols><sheetData>${[cols, ...rows].map((r, i) => `<row r="${i + 1}">${r.map((v, c) => cell(v, i + 1, c, !i)).join('')}</row>`).join('')}</sheetData></worksheet>`]]);
  }
  function ods(cols, rows, sheet = 'FluidMileage') {
    const cell = v => typeof v === 'number' && isFinite(v) ? `<table:table-cell office:value-type="float" office:value="${v}"><text:p>${v}</text:p></table:table-cell>` : `<table:table-cell office:value-type="string"><text:p>${x(v)}</text:p></table:table-cell>`, M = 'application/vnd.oasis.opendocument.spreadsheet';
    return zip([['mimetype', M], ['META-INF/manifest.xml', XML + `<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2"><manifest:file-entry manifest:full-path="/" manifest:media-type="${M}"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/></manifest:manifest>`],
      ['content.xml', XML + `<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.2"><office:body><office:spreadsheet><table:table table:name="${x(sheet)}">${[cols, ...rows].map(r => `<table:table-row>${r.map(cell).join('')}</table:table-row>`).join('')}</table:table></office:spreadsheet></office:body></office:document-content>`]]);
  }
  // Reads the first sheet of an .xlsx or .ods file into rows of text.
  async function read(buf) {
    const d = new DataView(buf), u8 = new Uint8Array(buf), dec = new TextDecoder(); let e = buf.byteLength - 22; while (e >= 0 && d.getUint32(e, true) !== 0x06054b50) e--; if (e < 0) throw Error('zip');
    let p = d.getUint32(e + 16, true); const map = {}; for (let i = d.getUint16(e + 10, true); i--;) { const nl = d.getUint16(p + 28, true); map[dec.decode(u8.subarray(p + 46, p + 46 + nl))] = [d.getUint16(p + 10, true), d.getUint32(p + 20, true), d.getUint32(p + 24, true), d.getUint32(p + 42, true)]; p += 46 + nl + d.getUint16(p + 30, true) + d.getUint16(p + 32, true); }
    const get = async n => { const f = map[n]; if (!f) return null; if (f[2] > 5e7) throw Error('large'); const s = f[3] + 30 + d.getUint16(f[3] + 26, true) + d.getUint16(f[3] + 28, true), b = u8.subarray(s, s + f[1]); return new DOMParser().parseFromString(f[0] ? await new Response(new Blob([b]).stream().pipeThrough(new DecompressionStream('deflate-raw'))).text() : dec.decode(b), 'text/xml'); };
    const T = (n, t) => [...n.getElementsByTagName(t)];
    if (map['content.xml']) return T(T(await get('content.xml'), 'table:table')[0], 'table:table-row').map(r => T(r, 'table:table-cell').flatMap(c => Array(Math.min(50, +(c.getAttribute('table:number-columns-repeated') || 1))).fill(T(c, 'text:p').map(q => q.textContent).join(' ')))).filter(r => r.some(Boolean));
    const ss = await get('xl/sharedStrings.xml'), str = ss ? T(ss, 'si').map(n => T(n, 't').map(t => t.textContent).join('')) : [], name = Object.keys(map).filter(k => /^xl\/worksheets\/sheet\d+\.xml$/.test(k)).sort()[0], sh = await get(name);
    const st = await get('xl/styles.xml'), xf = st && T(st, 'cellXfs')[0], dates = xf ? T(xf, 'xf').map(n => { const i = +n.getAttribute('numFmtId'); return (i >= 14 && i <= 22) || i > 163; }) : [];
    return T(sh, 'row').map(r => { const o = []; T(r, 'c').forEach(c => { let i = 0; for (const ch of c.getAttribute('r').replace(/\d/g, '')) i = i * 26 + ch.charCodeAt(0) - 64; const v = T(c, 'v')[0]?.textContent ?? '', t = c.getAttribute('t'); o[i - 1] = t === 's' ? str[+v] : t === 'inlineStr' ? T(c, 't').map(q => q.textContent).join('') : v && dates[+c.getAttribute('s')] && +v > 20000 && +v < 90000 ? new Date(Math.round((+v - 25569) * 864e5)).toISOString().slice(0, 10) : v; }); return Array.from(o, v => v ?? ''); }).filter(r => r.some(Boolean));
  }
  window.Files = { xlsx, ods, read, x };
})();
