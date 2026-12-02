import sys
from PIL import Image
paths=sys.argv[2:]; out=sys.argv[1]
ims=[Image.open(p).convert('RGB') for p in paths]
H=380
ims=[im.resize((max(1,int(im.width*H/im.height)),H)) for im in ims]
W=sum(i.width for i in ims)+20*len(ims)
o=Image.new('RGB',(W,H),'white');x=0
for im in ims: o.paste(im,(x,0)); x+=im.width+20
o.save(out)
