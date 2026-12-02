"""Generate mirror-gate Weyl-coordinate rows from the independent formulas and float mirror."""
import argparse
import pathlib
import platform
import sys

import numpy as np
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as f
import mirror as m


def swap(dtype):
    return np.array([[1,0,0,0],[0,0,1,0],[0,1,0,0],[0,0,0,1]], dtype=dtype)


def records(dtype):
    eps = np.finfo(dtype).eps
    names = {"I": [0,0,0], "CNOT": [np.pi/4,0,0], "iSWAP": [np.pi/4,np.pi/4,0],
             "SWAP": [np.pi/4,np.pi/4,np.pi/4]}
    rng = np.random.default_rng(4401)
    points = [(k, np.array(v, dtype=dtype)) for k,v in names.items()]
    for i in range(8):
        a = rng.uniform(.25,.73); b = rng.uniform(.08,a); c = rng.uniform(-b,b)
        points.append(("interior", np.array([a,b,c], dtype=dtype)))
    for i in range(4): points.append(("face", np.array([np.pi/4-i*eps*64,.2,.03], dtype=dtype)))
    for name,c in points:
        u = np.array([[complex(z) for z in row] for row in f.g_can(*[f.mp.mpf(float(x)) for x in c])], dtype=np.complex128 if dtype is np.float64 else np.complex64)
        us = u @ swap(dtype)
        # Store the source operator; tested function applies SWAP itself.
        source = u
        u_mp = [[f.mp.mpc(complex(z)) for z in row] for row in us]
        o = f.weyl_of(u_mp, float(eps))
        # Route X: class invariants agree between u SWAP and Can(O).
        x = f.makhlin_s([[f.mp.mpc(complex(z)) for z in row] for row in us])
        y = f.makhlin_weyl(o)
        if max(abs(a-b) for a,b in zip(x,y)) > (1e-5 if eps > 1e-10 else 1e-10):
            raise AssertionError((name, x, y))
        yield name, source, o


def main():
    p=argparse.ArgumentParser(); p.add_argument('--date', required=True); date=p.parse_args().date
    root=pathlib.Path(__file__).resolve().parents[2]/'tests'/'data'
    for dtype,suffix in ((np.float64,''),(np.float32,'_f32')):
        lines=[f"# generator: tools/oracle/gen_weyl_mirror.py v1; date {date}; python {platform.python_version()}; mpmath {f.mp.__version__}; numpy {np.__version__}; scipy {f.scipy.__version__}; 60 digits; eps {np.finfo(dtype).eps}.",
               '# args: row-major complex matrix re;im; o: Weyl coordinates.',
               'function\tcase\targs\ttol\terror\to\tscale\tk\tx']
        for name,u,o in records(dtype):
            args=';'.join(str(v) for z in u.flat for v in (z.real,z.imag))
            out=';'.join(str(float(v)) for v in o)
            lines.append(f'mirror_weyl_coordinates\t{name}\t{args}\t-\t-\t{out}\t1\t8192\t-')
            ctext=';'.join(str(float(v)) for v in o)
            lines.append(f'mirror_from_weyl\t{name}\t{ctext}\t-\t-\t{out}\t1\t8192\t-')
        bad=';'.join(['1']+['0']*31)
        lines.append(f'mirror_weyl_coordinates\terror\t{bad}\t-\tInvalidInput:u\t-\t-\t-\t-')
        (root/f'weyl_mirror{suffix}.tsv').write_text('\n'.join(lines)+'\n')
if __name__=='__main__': main()
