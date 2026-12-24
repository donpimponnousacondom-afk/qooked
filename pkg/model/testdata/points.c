// Makes points.txt: asks QuakeSpasm's own code what leaf, view and light a map has at many points.
// RecursiveLightPoint, R_LightPoint and SV_AddToFatPVS are from QuakeSpasm (https://github.com/sezero/quakespasm),
// (C) id Software, John Fitzgibbons and others, GPL-2.0-or-later. The rest is a small loader for version 29 and BSP2.
//   gcc -O1 -ffp-contract=off -w -o points points.c -lm && ./points data/maps/start data/maps/lq_e1m1 ...
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <float.h>
typedef unsigned char byte; typedef float vec3_t[3]; typedef int qboolean;
#define q_min(a,b) (((a)<(b))?(a):(b))
#define DotProduct(x,y) (x[0]*y[0]+x[1]*y[1]+x[2]*y[2])
#define DoublePrecisionDotProduct(x,y) ((double)(x)[0]*(y)[0]+(double)(x)[1]*(y)[1]+(double)(x)[2]*(y)[2])
#define VectorCopy(a,b) {b[0]=a[0];b[1]=a[1];b[2]=a[2];}
#define VectorSubtract(a,b,c) {c[0]=a[0]-b[0];c[1]=a[1]-b[1];c[2]=a[2]-b[2];}
static float VectorLength(vec3_t v){return sqrt(DotProduct(v,v));}
#define SURF_DRAWTILED 1
#define MAXLIGHTMAPS 4
#define CONTENTS_SOLID -2
#define true 1
#define false 0
typedef struct{vec3_t normal;float dist;int type;}mplane_t;
typedef struct{float vecs[2][4];int miptex,flags;}mtexinfo_t;
typedef struct{int flags;mplane_t*plane;mtexinfo_t*texinfo;short texturemins[2],extents[2];byte styles[4];byte*samples;}msurface_t;
typedef struct mnode_s{int contents;mplane_t*plane;struct mnode_s*children[2];unsigned firstsurface,numsurfaces;int visofs;float mm[6];}mnode_t;
typedef mnode_t mleaf_t;
typedef struct{mnode_t*nodes,*leafs;msurface_t*surfaces;byte*lightdata;byte*visdata;int numleafs;}qmodel_t;
static struct{qmodel_t*worldmodel;}cl; static int d_lightstylevalue[256]; static vec3_t lightspot,lightcolor;
int RecursiveLightPoint (vec3_t color, mnode_t *node, vec3_t rayorg, vec3_t start, vec3_t end, float *maxdist)
{
	float		front, back, frac;
	vec3_t		mid;

loc0:
	if (node->contents < 0)
		return false;		// didn't hit anything

// calculate mid point
	if (node->plane->type < 3)
	{
		front = start[node->plane->type] - node->plane->dist;
		back = end[node->plane->type] - node->plane->dist;
	}
	else
	{
		front = DotProduct(start, node->plane->normal) - node->plane->dist;
		back = DotProduct(end, node->plane->normal) - node->plane->dist;
	}

	// LordHavoc: optimized recursion
	if ((back < 0) == (front < 0))
//		return RecursiveLightPoint (color, node->children[front < 0], rayorg, start, end, maxdist);
	{
		node = node->children[front < 0];
		goto loc0;
	}

	frac = front / (front-back);
	mid[0] = start[0] + (end[0] - start[0])*frac;
	mid[1] = start[1] + (end[1] - start[1])*frac;
	mid[2] = start[2] + (end[2] - start[2])*frac;

// go down front side
	if (RecursiveLightPoint (color, node->children[front < 0], rayorg, start, mid, maxdist))
		return true;	// hit something
	else
	{
		int i, ds, dt;
		msurface_t *surf;
	// check for impact on this node
		VectorCopy (mid, lightspot);
		//lightplane = node->plane;

		surf = cl.worldmodel->surfaces + node->firstsurface;
		for (i = 0;i < node->numsurfaces;i++, surf++)
		{
			float sfront, sback, dist;
			vec3_t raydelta;

			if (surf->flags & SURF_DRAWTILED)
				continue;	// no lightmaps

		// ericw -- added double casts to force 64-bit precision.
		// Without them the zombie at the start of jam3_ericw.bsp was
		// incorrectly being lit up in SSE builds.
			ds = (int) ((double) DoublePrecisionDotProduct (mid, surf->texinfo->vecs[0]) + surf->texinfo->vecs[0][3]);
			dt = (int) ((double) DoublePrecisionDotProduct (mid, surf->texinfo->vecs[1]) + surf->texinfo->vecs[1][3]);

			if (ds < surf->texturemins[0] || dt < surf->texturemins[1])
				continue;

			ds -= surf->texturemins[0];
			dt -= surf->texturemins[1];

			if (ds > surf->extents[0] || dt > surf->extents[1])
				continue;

			if (surf->plane->type < 3)
			{
				sfront = rayorg[surf->plane->type] - surf->plane->dist;
				sback = end[surf->plane->type] - surf->plane->dist;
			}
			else
			{
				sfront = DotProduct(rayorg, surf->plane->normal) - surf->plane->dist;
				sback = DotProduct(end, surf->plane->normal) - surf->plane->dist;
			}
			VectorSubtract(end, rayorg, raydelta);
			dist = sfront / (sfront - sback) * VectorLength(raydelta);

			if (!surf->samples)
			{
				// We hit a surface that is flagged as lightmapped, but doesn't have actual lightmap info.
				// Instead of just returning black, we'll keep looking for nearby surfaces that do have valid samples.
				// This fixes occasional pitch-black models in otherwise well-lit areas in DOTM (e.g. mge1m1, mge4m1)
				// caused by overlapping surfaces with mixed lighting data.
				const float nearby = 8.f;
				dist += nearby;
				*maxdist = q_min(*maxdist, dist);
				continue;
			}

			if (dist < *maxdist)
			{
				// LordHavoc: enhanced to interpolate lighting
				byte *lightmap;
				int maps, line3, dsfrac = ds & 15, dtfrac = dt & 15, r00 = 0, g00 = 0, b00 = 0, r01 = 0, g01 = 0, b01 = 0, r10 = 0, g10 = 0, b10 = 0, r11 = 0, g11 = 0, b11 = 0;
				float scale;
				line3 = ((surf->extents[0]>>4)+1)*3;

				lightmap = surf->samples + ((dt>>4) * ((surf->extents[0]>>4)+1) + (ds>>4))*3; // LordHavoc: *3 for color

				for (maps = 0;maps < MAXLIGHTMAPS && surf->styles[maps] != 255;maps++)
				{
					scale = (float) d_lightstylevalue[surf->styles[maps]] * 1.0 / 256.0;
					r00 += (float) lightmap[      0] * scale;g00 += (float) lightmap[      1] * scale;b00 += (float) lightmap[2] * scale;
					r01 += (float) lightmap[      3] * scale;g01 += (float) lightmap[      4] * scale;b01 += (float) lightmap[5] * scale;
					r10 += (float) lightmap[line3+0] * scale;g10 += (float) lightmap[line3+1] * scale;b10 += (float) lightmap[line3+2] * scale;
					r11 += (float) lightmap[line3+3] * scale;g11 += (float) lightmap[line3+4] * scale;b11 += (float) lightmap[line3+5] * scale;
					lightmap += ((surf->extents[0]>>4)+1) * ((surf->extents[1]>>4)+1)*3; // LordHavoc: *3 for colored lighting
				}

				color[0] += (float) ((int) ((((((((r11-r10) * dsfrac) >> 4) + r10)-((((r01-r00) * dsfrac) >> 4) + r00)) * dtfrac) >> 4) + ((((r01-r00) * dsfrac) >> 4) + r00)));
				color[1] += (float) ((int) ((((((((g11-g10) * dsfrac) >> 4) + g10)-((((g01-g00) * dsfrac) >> 4) + g00)) * dtfrac) >> 4) + ((((g01-g00) * dsfrac) >> 4) + g00)));
				color[2] += (float) ((int) ((((((((b11-b10) * dsfrac) >> 4) + b10)-((((b01-b00) * dsfrac) >> 4) + b00)) * dtfrac) >> 4) + ((((b01-b00) * dsfrac) >> 4) + b00)));
			}
			return true; // success
		}

	// go down back side
		return RecursiveLightPoint (color, node->children[front >= 0], rayorg, mid, end, maxdist);
	}
}
int R_LightPoint (vec3_t p)
{
	vec3_t		end;
	float		maxdist = 8192.f; //johnfitz -- was 2048

	if (!cl.worldmodel->lightdata)
	{
		lightcolor[0] = lightcolor[1] = lightcolor[2] = 255;
		return 255;
	}

	end[0] = p[0];
	end[1] = p[1];
	end[2] = p[2] - maxdist;

	lightcolor[0] = lightcolor[1] = lightcolor[2] = 0;
	RecursiveLightPoint (lightcolor, cl.worldmodel->nodes, p, p, end, &maxdist);
	return ((lightcolor[0] + lightcolor[1] + lightcolor[2]) * (1.0f / 3.0f));
}
static byte fat[8192],row[8192]; static int fatbytes;
static byte*pvs_of(mleaf_t*l,qmodel_t*m){int r=(m->numleafs+7)>>3;byte*o=row;if(l==m->leafs||l->visofs<0||!m->visdata){memset(row,255,r);return row;}byte*in=m->visdata+l->visofs;
 do{if(*in){*o++=*in++;continue;}int c=in[1];in+=2;while(c){if(o==row+r)return row;*o++=0;c--;}}while(o-row<r);return row;}
static void SV_AddToFatPVS(vec3_t org,mnode_t*node){while(1){if(node->contents<0){if(node->contents!=CONTENTS_SOLID){byte*p=pvs_of(node,cl.worldmodel);for(int i=0;i<fatbytes;i++)fat[i]|=p[i];}return;}
 float d=DotProduct(org,node->plane->normal)-node->plane->dist; if(d>8)node=node->children[0];else if(d<-8)node=node->children[1];else{SV_AddToFatPVS(org,node->children[0]);node=node->children[1];}}}
static unsigned crc(unsigned c,const void*p,int n){const byte*b=p;c=~c;while(n--){c^=*b++;for(int k=0;k<8;k++)c=c&1?(c>>1)^0xedb88320u:c>>1;}return ~c;}
static byte*load(const char*n,long*len){FILE*f=fopen(n,"rb");if(!f)return 0;fseek(f,0,2);*len=ftell(f);rewind(f);byte*b=malloc(*len+16);fread(b,1,*len,f);fclose(f);return b;}
int main(int c,char**v){for(int a=1;a<c;a++){char p[500];long len,ll;sprintf(p,"%s.bsp",v[a]);byte*d=load(p,&len);sprintf(p,"%s.lit",v[a]);byte*lit=load(p,&ll);
 int W=*(int*)d==0x32505342; if(*(int*)d!=29&&!W)continue; int*h=(int*)d+1;
#define L(i) (d+h[2*(i)])
#define N(i,s) (h[2*(i)+1]/(s))
 qmodel_t m;memset(&m,0,sizeof m);cl.worldmodel=&m;for(int i=0;i<256;i++)d_lightstylevalue[i]=256;
 int nl=N(8,1);m.lightdata=malloc(nl*3+99);if(lit)memcpy(m.lightdata,lit+8,nl*3);else for(int i=0;i<nl*3;i++)m.lightdata[i]=L(8)[i/3];
 int np=N(1,20);mplane_t*pl=(mplane_t*)L(1);mtexinfo_t*ti=(mtexinfo_t*)L(6);
 int nf=N(7,W?28:20);m.surfaces=calloc(nf,sizeof(msurface_t));int*se=(int*)L(13);unsigned short*ed=(unsigned short*)L(12);unsigned*el=(unsigned*)ed;
#define E(i) (W?el[i]:ed[i])
float*ve=(float*)L(3);
 for(int i=0;i<nf;i++){byte*f=L(7)+(W?28:20)*i;msurface_t*s=m.surfaces+i;int*fi=(int*)f;s->plane=pl+(W?fi[0]:*(unsigned short*)f);s->texinfo=ti+(W?fi[4]:*(unsigned short*)(f+10));int fe=W?fi[2]:fi[1],ne=W?fi[3]:*(unsigned short*)(f+8);if(W)f+=8;
  if(s->texinfo->flags&1)s->flags=1;memcpy(s->styles,f+12,4);int lo=*(int*)(f+16);s->samples=lo<0?0:m.lightdata+lo*3;
  float mi[2]={FLT_MAX,FLT_MAX},ma[2]={-FLT_MAX,-FLT_MAX};for(int k=0;k<ne;k++){int e=se[fe+k];float*q=ve+3*(e>=0?E(2*e):E(-2*e+1));for(int j=0;j<2;j++){float val=(double)q[0]*(double)s->texinfo->vecs[j][0]+(double)q[1]*(double)s->texinfo->vecs[j][1]+(double)q[2]*(double)s->texinfo->vecs[j][2]+(double)s->texinfo->vecs[j][3];if(val<mi[j])mi[j]=val;if(val>ma[j])ma[j]=val;}}
  for(int j=0;j<2;j++){int b0=floor(mi[j]/16),b1=ceil(ma[j]/16);s->texturemins[j]=b0*16;s->extents[j]=(b1-b0)*16;}}
 int nlf=N(10,W?44:28);m.leafs=calloc(nlf,sizeof(mnode_t));for(int i=0;i<nlf;i++){byte*f=L(10)+(W?44:28)*i;m.leafs[i].contents=*(int*)f;m.leafs[i].visofs=*(int*)(f+4);for(int k=0;k<6;k++)m.leafs[i].mm[k]=W?((float*)(f+8))[k]:((short*)(f+8))[k];}
 int nn=N(5,W?44:24);m.nodes=calloc(nn,sizeof(mnode_t));for(int i=0;i<nn;i++){byte*f=L(5)+(W?44:24)*i;mnode_t*n=m.nodes+i;n->plane=pl+*(int*)f;for(int k=0;k<2;k++){int q=W?((int*)(f+4))[k]:((unsigned short*)(f+4))[k];n->children[k]=W?(q>=0?m.nodes+q:m.leafs-1-q):q<nn?m.nodes+q:m.leafs+65535-q;}n->firstsurface=W?*(int*)(f+36):*(unsigned short*)(f+20);n->numsurfaces=W?*(int*)(f+40):*(unsigned short*)(f+22);}
 m.visdata=N(4,1)?L(4):0;m.numleafs=*(int*)(L(14)+52);
 unsigned cl_=0,cv=0,cc=0,cs=0;int lit_=0;
 for(int i=1;i<nlf;i+=7){float*b=m.leafs[i].mm;vec3_t p={(b[0]+b[3])*0.5f,(b[1]+b[4])*0.5f,(b[2]+b[5])*0.5f};
  mnode_t*n=m.nodes;while(n->contents>=0){float dd=DotProduct(p,n->plane->normal)-n->plane->dist;n=n->children[dd>0?0:1];}int li=n-m.leafs;cl_=crc(cl_,&li,4);
  fatbytes=(m.numleafs+7)>>3;memset(fat,0,fatbytes);SV_AddToFatPVS(p,m.nodes);cv=crc(cv,fat,fatbytes);
  R_LightPoint(p);int col[3]={lightcolor[0],lightcolor[1],lightcolor[2]};if(col[0]+col[1]+col[2])lit_++;cc=crc(cc,col,12);
  for(int j=0;j<256;j++)d_lightstylevalue[j]=(j*37+100)%300;R_LightPoint(p);for(int j=0;j<3;j++)col[j]=lightcolor[j];cs=crc(cs,col,12);for(int j=0;j<256;j++)d_lightstylevalue[j]=256;}
 char*s=strrchr(v[a],'/');printf("%s %u %u %u %d %u\n",s?s+1:v[a],cl_,cv,cc,lit_,cs);}
}
