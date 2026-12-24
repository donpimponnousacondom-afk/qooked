import sys,glob
from PIL import Image
# sheet.py OUT COLS FOLDER...   all pictures of the folders in one sheet
out,cols=sys.argv[1],int(sys.argv[2])
f=[p for d in sys.argv[3:] for p in sorted(glob.glob(d+"/*.png"))]
im=[Image.open(p).convert("RGB") for p in f]
w,h=im[0].size; rows=(len(im)+cols-1)//cols
s=Image.new("RGB",(cols*(w+2),rows*(h+2)))
for i,p in enumerate(im): s.paste(p,((i%cols)*(w+2),(i//cols)*(h+2)))
s.save(out); print(out,s.size,len(im))
