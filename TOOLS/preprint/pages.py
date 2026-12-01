"""A page's picture cut into sheets: `pages.py page.ppm out-dir [height]`.

The picture is one tall page, as `wildbang --read PAGE --picture page.ppm` draws it. A sheet is as wide as the
picture and `height` rows tall (the width times the root of two, an A4's shape, unless said). A sheet ends at the last
row at or before its foot that is bare paper all the way across, so no line of text and no picture is cut where a
bare row can be found; what is left of the sheet is paper. Each sheet is written to out-dir as sheet-NNNN.ppm.
Needs Python 3 and nothing else."""
import sys

def main(source, out, height=None):
    with open(source, 'rb') as f:
        assert f.readline().strip() == b'P6'
        width, rows = map(int, f.readline().split())
        assert f.readline().strip() == b'255'
        height = int(height) if height else round(width * 2 ** 0.5)
        stride = width * 3
        data = f.read()
    paper = data[:3] * width                      # the first row's first dot is paper
    bare = [data[r * stride:(r + 1) * stride] == paper for r in range(rows)]
    top, sheet = 0, 0
    while top < rows:
        foot = min(top + height, rows)
        if foot < rows:
            cut = next((r for r in range(foot, top + height // 2, -1) if bare[r - 1]), foot)
        else:
            cut = rows
        # A sheet that would be bare is the page's own foot: nothing is written.
        if any(not b for b in bare[top:cut]):
            sheet += 1
            with open(f'{out}/sheet-{sheet:04d}.ppm', 'wb') as g:
                g.write(b'P6\n%d %d\n255\n' % (width, height))
                g.write(data[top * stride:cut * stride])
                g.write(paper * (height - (cut - top)))
        top = cut
    print(sheet)

if __name__ == '__main__':
    main(*sys.argv[1:])
