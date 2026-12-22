// Stateless native presentation code. Buffers are borrowed for the duration of
// a call, top-down premultiplied BGRA, 4 * width bytes per row.
#define NOMINMAX
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <d2d1.h>
using std::min;
using std::max;
using std::clamp;
using Byte = uint8_t;

struct Rect { float x, y, w, h; };
struct Edge { float d, nx, ny; };
static float sat(float x) { return clamp(x, 0.f, 1.f); }
static float sq(float x) { return x*x; }
static float mix(float a, float b, float t) { return a+(b-a)*t; }

static Edge edge(float x, float y, Rect box, float r) {
    float dx=x-box.x-box.w*.5f, dy=y-box.y-box.h*.5f;
    float a=fabsf(dx)-box.w*.5f+r, b=fabsf(dy)-box.h*.5f+r;
    if (a>0 && b>0) {
        float len=sqrtf(a*a+b*b);
        return {len-r, copysignf(a/len,dx),copysignf(b/len,dy)};
    }
    return a>b ? Edge{a-r,copysignf(1.f,dx),0} : Edge{b-r,0,copysignf(1.f,dy)};
}

struct Image {
    const Byte* data;
    int w,h;
    float at(float x,float y,int c) const {
        x=clamp(x,0.f,float(w-1)); y=clamp(y,0.f,float(h-1));
        int i=int(x), j=int(y), a=(i+j*w)*4+c;
        int b=a+(i+1<w ? 4 : 0), s=j+1<h ? w*4 : 0;
        return mix(mix(data[a],data[b],x-i),mix(data[a+s],data[b+s],x-i),y-j);
    }
};

extern "C" void tint(float* bgra, int panel, int dark, int wallpaper) noexcept {
    if (!wallpaper) {
        bgra[0]=dark?34.f:234.f; bgra[1]=dark?29.f:233.f; bgra[2]=dark?27.f:233.f;
        bgra[3]=panel?(dark?.89f:.85f):(dark?.54f:.28f);
        return;
    }
    float y=bgra[0]*.072f+bgra[1]*.715f+bgra[2]*.213f;
    // Preserve warm/cool boundaries with refined Liquid Glass translucency.
    float l=dark ? (panel?14.f+.22f*y:14.f+.36f*y)
                 : (panel?max(180.f,52.f+.75f*y):56.f+.74f*y);
    float chroma=dark?(panel?.36f:.65f):(panel?.80f:.92f);
    for (int c=0;c<3;c++) bgra[c]=clamp(l+(bgra[c]-y)*chroma,0.f,255.f);
    bgra[3]=panel?(dark?.90f:.88f):(dark?.62f:.48f);
}

struct Surface {
    Rect shape, bounds;
    float radius, tip, density, scale;
    int x,y,sw,sh,dark;
};
static_assert(sizeof(Surface)==68);

extern "C" void surface(const Surface* s, Byte* dst, int w,int h,
                        const Byte* src,int pw,int ph) noexcept {
    Image paper{src,pw,ph};
    float fit=src?max(float(s->sw)/pw,float(s->sh)/ph):1.f;
    bool panel=s->tip>=0;
    for(int j=0;j<h;j++) for(int i=0;i<w;i++) {
        float x=s->bounds.x+(i+.5f)/s->density,y=s->bounds.y+(j+.5f)/s->density;
        Edge e=edge(x,y,s->shape,s->radius);
        if(panel && y<s->shape.y+7.f) {
            float dx=x-s->tip;
            float arrow=(sqrtf(dx*dx+3.f)+1.06f*(s->shape.y-y)-15.f)*.686f;
            // Smoothly join the pointer to the top sheet.
            float f=sat(.5f+.5f*(e.d-arrow)/5.f);
            e={mix(e.d,arrow,f)-5.f*f*(1-f),mix(e.nx,.69f*dx/sqrtf(dx*dx+3.f),f),mix(e.ny,-.724f,f)};
        }
        Byte* out=dst+(j*w+i)*4;
        float coverage=sat(.5f-e.d*s->density);
        float shadow=30.f*sq(sat(1.f-max(0.f,e.d-e.ny*1.5f)/5.5f));
        if(coverage<=0) { out[3]=Byte(shadow); continue; }
        float z=max(0.f,-e.d), rim=sat(1-z/(panel?11.f:8.f));
        float bend=(panel?13.f:9.5f)*rim*rim*(.76f+.24f*rim);
        float col[4]={};
        if(src) {
            float u=(s->x+x*s->scale-s->sw*.5f)/fit+pw*.5f-.5f;
            float v=(s->y+y*s->scale-s->sh*.5f)/fit+ph*.5f-.5f;
            for(int c=0;c<3;c++){
                float delta=bend*(1.f+.049f*(1-c))*s->scale/fit;
                col[c]=paper.at(u-e.nx*delta,v-e.ny*delta,c);
            }
        }
        tint(col,panel,s->dark,src!=nullptr);
        // Directional Liquid Glass specular lip: brightest along top-left key light.
        float key=sat(-e.nx*.46f-e.ny*.89f);
        float bounce=sat(e.nx*.40f+e.ny*.91f);
        float lip=sat(1.f-fabsf(z-.45f)*1.45f);
        float rimStrength=s->dark?(panel?.22f:.26f):(panel?.42f:.52f);
        float shine=lip*(.05f+rimStrength*(.38f*key*key+.16f*bounce*bounce))+.024f*sq(rim)*key;
        float occlusion=(s->dark?.05f:.035f)*sq(rim)*(1-lip);
        float a=mix(col[3],1.f,shine)*coverage;
        for(int c=0;c<3;c++) out[c]=Byte(mix(col[c]*(1-occlusion),255,shine)*a);
        out[3]=Byte(255*a+shadow*(1-coverage));
    }
}

// A moving lens samples only the UI pixels beneath its footprint. The source is
// frozen before writing, so a highlight never feeds back into its next frame.
struct Capsule { Rect box; float strength, lift, radius; };
extern "C" void refract(Byte* frame,int w,int h,Byte* scratch,const Capsule* lens,float dpi) noexcept {
    Rect b=lens->box;
    float k=sat(lens->strength), lift=sat(lens->lift);
    if(k==0 || b.w<=0 || b.h<=0) return;
    int x0=clamp(int((b.x-8)*dpi),0,w), y0=clamp(int((b.y-8)*dpi),0,h);
    int x1=clamp(int(ceilf((b.x+b.w+8)*dpi)),0,w),y1=clamp(int(ceilf((b.y+b.h+10)*dpi)),0,h);
    if(x0>=x1||y0>=y1) return;
    Image img{scratch,x1-x0,y1-y0};
    for(int y=y0;y<y1;y++)
        memcpy(scratch+(y-y0)*img.w*4,frame+(y*w+x0)*4,img.w*4);
    for(int y=y0;y<y1;y++) for(int x=x0;x<x1;x++) {
        float u=(x+.5f)/dpi, v=(y+.5f)/dpi;
        Edge e=edge(u,v,b,min(lens->radius,min(b.w,b.h)*.5f));
        Byte* px=frame+(y*w+x)*4;
        float mask=sat(.5f-e.d*dpi)*k;
        if(mask<=0) {
            float shadow=k*.15f*sq(sat(1-(e.d-e.ny*1.8f)/6.f));
            for(int c=0;c<3;c++) px[c]=Byte(px[c]*(1-shadow));
            px[3]=Byte(mix(px[3],255,shadow));
            continue;
        }
        float depth=max(0.f,-e.d);
        float rim=sat(1-depth/min(10.f,b.h*.24f));
        float bulge=lift*.085f;
        float sx=x-x0-(u-b.x-b.w*.5f)*bulge*dpi;
        float sy=y-y0-(v-b.y-b.h*.5f)*bulge*dpi;
        float shift=(1.8f+lift*6.5f)*sq(rim)*dpi;
        float shine=sat(1-fabsf(depth-.65f))*(.11f+.36f*sq(sq(.55f*e.nx+.83f*e.ny)));
        float tintAmount=.062f+shine+.028f*rim;
        float alpha=mix(img.at(sx-shift*e.nx,sy-shift*e.ny,3),255,tintAmount);
        float outA=mix(px[3],alpha,mask);
        for(int c=0;c<3;c++) {
            float delta=shift*(1+(1-c)*.14f*lift);
            float base=img.at(sx-delta*e.nx,sy-delta*e.ny,c);
            float l=mix(base*(1-.11f*sq(rim)),255,tintAmount);
            px[c]=Byte(min(outA,mix(px[c],l,mask)));
        }
        px[3]=Byte(outA);
    }
}

#include "motion.h"
#include "controls.h"

#include "components.h"
