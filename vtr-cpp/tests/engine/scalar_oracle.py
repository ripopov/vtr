"""Decode byte-plane pages independently of the C++ reader and type traversal."""
import subprocess
import sys
from schema_oracle import Cursor
from records_oracle import decompress
for codec in range(3):
    block=bytes.fromhex(subprocess.check_output([sys.argv[1],str(codec)],text=True))
    r=Cursor(block)
    assert r.fixed(8)==7
    bounds=[r.fixed(8) for _ in range(14)]
    assert bounds[:4]==[2000,0,1,3999]
    generators,pages=r.fixed(4),r.fixed(4)
    ids=[r.fixed(4) for _ in range(generators)]
    assert ids==[4,9]
    headers=[([r.fixed(8) for _ in range(14)],[r.fixed(4) for _ in range(3)]) for _ in range(pages)]
    blobs=r.take(len(block)-r.offset)
    observed=[]
    for b,(offset,length,raw_length) in headers:
        raw=decompress(blobs[offset:offset+length]); assert len(raw)==raw_length<=4096
        page=Cursor(raw);assert page.fixed(1)==2 and page.fixed(4)==23
        n=page.fixed(4);assert n==b[0] and b[1]==0
        columns=[]
        for column in range(9):
            descriptor = page.fixed(1)
            relative = column >= 6 and descriptor & 16
            width = descriptor ^ (16 if relative else 0)
            if column >= 6 and descriptor in (9, 10, 11):
                bits = 1 << (descriptor - 9)
                data = page.take((bits * n + 7) // 8)
                values = [(data[bits*i//8] >> (bits*i%8)) & ((1 << bits)-1) for i in range(n)]
            else:
                assert width <= 8
                planes=page.take(width*n)
                values=[sum(planes[byte*n+i]<<(8*byte) for byte in range(width)) for i in range(n)]
                assert width==max(values).bit_length()//8+(max(values).bit_length()%8!=0)
            if column == 0:
                from itertools import accumulate
                values = list(accumulate(values))
            elif column == 2:
                for i in range(1, n):
                    delta = (values[i] >> 1) ^ -(values[i] & 1)
                    values[i] = (values[i-1] + delta) % 2**64
            elif relative:
                values = [(owner + ((value >> 1) ^ -(value & 1))) % 2**64
                          for owner, value in zip(columns[0], values)]
            columns.append(values)
        page.done()
        for row in zip(*columns):
            record,gen,begin,duration,parent,classification,*args=row
            i=(record-1)//2
            assert record==i*2+1 and ids[gen]==(4 if i%2 else 9)
            assert begin==(i*117)%9000 and duration==i%99 and parent==(1 if i else 0)
            assert classification==(i%6)*16+i%5
            assert args==[i,i%19,0 if i%3 else 2**64-1]
            observed.append(i)
    assert observed==list(range(2000))
print('Independent byte-plane oracle passed for stored, LZ4 and Zstandard pages')
