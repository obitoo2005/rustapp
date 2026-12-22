// Direct2D primitives shared by the quick panel and expanded Island.
extern "C" void control_symbol(ID2D1RenderTarget* dc,ID2D1SolidColorBrush* brush,
                               int kind,Rect b,uint32_t color,float alpha) noexcept {
    auto ink=D2D1::ColorF(color,alpha);
    brush->SetColor(ink);
    float cx=b.x+b.w*.5f, cy=b.y+b.h*.5f;
    float scale=min(b.w,b.h)/(kind>=10?48.f:((kind==4 || kind==5)?51.f:44.f));
    auto pt=[&](float x,float y) {return D2D1::Point2F(cx+x*scale,cy+y*scale);};
    auto dot=[&](float x,float y,float r) {
        dc->FillEllipse(D2D1::Ellipse(pt(x,y),r*scale,r*scale),brush);
    };
    auto line=[&](float x,float y,float xx,float yy,float width=2.f) {
        dc->DrawLine(pt(x,y),pt(xx,yy),brush,width*scale);
        dot(x,y,width*.5f); dot(xx,yy,width*.5f);
    };
    auto box=[&](float x,float y,float w,float h,float r,bool fill) {
        auto p=pt(x,y);
        auto q=D2D1::RoundedRect(D2D1::RectF(p.x,p.y,p.x+w*scale,p.y+h*scale),r*scale,r*scale);
        if(fill) dc->FillRoundedRectangle(q,brush); else dc->DrawRoundedRectangle(q,brush,2.f*scale);
    };
    auto triangle=[&](float x,float y,float dir) {
        // Rounded wedges using a closed path.
        ID2D1Factory* factory=nullptr;
        dc->GetFactory(&factory);
        ID2D1PathGeometry* path=nullptr;
        if(SUCCEEDED(factory->CreatePathGeometry(&path))) {
            ID2D1GeometrySink* sink=nullptr;
            if(SUCCEEDED(path->Open(&sink))) {
                sink->BeginFigure(pt(x-7*dir,y-8),D2D1_FIGURE_BEGIN_FILLED);
                sink->AddLine(pt(x+7*dir,y)); sink->AddLine(pt(x-7*dir,y+8));
                sink->EndFigure(D2D1_FIGURE_END_CLOSED);
                if(SUCCEEDED(sink->Close())) { dc->FillGeometry(path,brush); dc->DrawGeometry(path,brush,1.4f*scale); }
                sink->Release();
            }
            path->Release();
        }
        factory->Release();
    };
    switch(kind) {
        case 0:
            for(float radius : {10.f,16.f}) {
                for(int i=-10;i<10;i++) {
                    float a=i*.077f, z=a+.077f;
                    line(radius*sinf(a),8-radius*cosf(a),radius*sinf(z),8-radius*cosf(z),3.2f);
                }
            }
            dot(0,5,2.5f); break;
        case 1:
            line(-7,-6,7,5); line(7,5,0,11); line(0,11,0,-11); line(0,-11,7,-5); line(7,-5,-7,6); break;
        case 2:
            line(-10,0,10,0,3.6f); line(-9,-4,-7,0); line(-9,4,-7,0);
            line(-3,-10,3,0,2.8f); line(-3,10,3,0,2.8f); break;
        case 3:
            for(int i=-20;i<=20;i++) {
                float y=i*.5f;
                float x=sqrtf(max(0.f,100-y*y)), end=x;
                if(y<5) end=min(x,5-sqrtf(max(0.f,100-sq(y+5))));
                if(end>-x) dc->DrawLine(pt(-x,y),pt(end,y),brush,.82f*scale);
            }
            break;
        case 4:
            box(-10,0,20,10,1.5f,false);
            for(int i=-3;i<=3;i++) dot(2.5f*i,3,.78f);
            line(-4,7,4,7,1.4f); line(-7,-6,-5,-4); line(7,-6,5,-4); line(0,-9,0,-5); break;
        case 5:
            box(-3,-3,14,11,1.5f,false); line(-6,4,-10,4,1.6f); line(-10,4,-10,-8,1.6f);
            line(-10,-8,4,-8,1.6f); line(4,-8,4,-6,1.6f); break;
        case 6:
            dc->DrawEllipse(D2D1::Ellipse(pt(0,0),6.5f*scale,6.5f*scale),brush,2*scale);
            for(int i=0;i<8;i++) {
                float x=cosf(i*.785398f), y=sinf(i*.785398f);
                line(10*x,10*y,14*x,14*y);
            }
            break;
        case 10: box(-12,-10,5,20,2,true); triangle(3,0,-1); break;
        case 11: box(-9,-11,6.5f,22,2,true); box(2.5f,-11,6.5f,22,2,true); break;
        case 12: box(7,-10,5,20,2,true); triangle(-3,0,1); break;
        case 13: triangle(1,0,1); break;
        case 14: // Live
            box(-13,-11,26,22,3,false);
            line(-12,2,-7,2); line(-7,2,-3,-6); line(-3,-6,1,6);
            line(1,6,6,-2); line(6,-2,9,2); line(9,2,12,2); break;
        case 15:
            for(int i=-1;i<=1;i++) {
                float y=i*8.f, x=i==0?-5.f:4.f;
                line(-12,y,x-3,y); line(x+3,y,12,y);
                dc->DrawEllipse(D2D1::Ellipse(pt(x,y),2.6f*scale,2.6f*scale),brush,1.9f*scale);
            }
            break;
        case 16:
            for(int j=-1;j<=1;j++) for(int i=-1;i<=1;i++)
                box(i*8.f-3,j*8.f-3,6,6,1.5f,false);
            break;
        case 17: // Audio output
            for(float r : {6.f,10.f,14.f}) for(int j=-20;j<20;j++) {
                float a=j*.117f, z=a+.117f;
                line(r*sinf(a),-2-r*cosf(a),r*sinf(z),-2-r*cosf(z),1.6f);
            }
            for(int j=0;j<12;j++) line(-j*.72f,j+2.f,j*.72f,j+2.f,1.5f);
            break;
        case 18: box(-12,-8,22,16,3,false); box(-9,-5,16,10,1.5f,true);
            line(13,-2,13,2,2.5f); break;
        case 19:
            for(int i=0;i<2;i++) {
                float x=i?8.f:-4.f,y=i?-6.f:3.f,r=i?6.f:9.f;
                for(int j=-12;j<=12;j++) {
                    float dx=r*sq(1-abs(j)/12.f);
                    line(x-dx,y+j*r/12.f,x+dx,y+j*r/12.f,1.3f);
                }
            }
            break;
        case 20: line(-10,0,10,0,3); line(0,-10,0,10,3); break;
        case 21:
            for(int i=-1;i<=1;i++) for(int j=0;j<24;j++) {
                auto petal=[&](float t) {
                    float x=5*sinf(t), y=11*(1-cosf(t));
                    float a=i*.82f;
                    return pt(x*cosf(a)+y*sinf(a),11-y*cosf(a)+x*sinf(a));
                };
                dc->DrawLine(petal(j*.2618f),petal((j+1)*.2618f),brush,2.f*scale);
            }
            break;
        case 22: line(0,-12,0,5); line(-7,-1,0,6); line(0,6,7,-1); line(-10,11,10,11); break;
        case 23: dc->DrawEllipse(D2D1::Ellipse(pt(0,0),12*scale,12*scale),brush,2*scale); dot(0,0,6); break;
        case 24:
            dc->DrawEllipse(D2D1::Ellipse(pt(0,2),11*scale,11*scale),brush,2*scale);
            line(0,2,0,-5); line(0,-10,0,-13); line(-2,-13,2,-13); line(8,-6,10,-8); break;
        case 25:
            for(float y : {-4.f,3.f}) {
                line(-13,y,0,y-7); line(0,y-7,13,y); line(13,y,0,y+7); line(0,y+7,-13,y);
            }
            break;
        case 26: box(-13,-6,26,12,2,false); line(-8,4,8,4); break;
        case 27: box(-14,-4,16,12,1,false); box(-1,-9,15,17,1,false); break;
        case 28: dot(0,-11,2.5f); line(-9,-6,0,-5,3); line(0,-5,9,-6,3);
            line(0,-5,0,1,4); line(0,0,-5,11,3); line(0,0,5,11,3); break;
        case 29: line(-7,-7,7,7,2.3f); line(7,-7,-7,7,2.3f); break;
        case 30: box(-13,-7,26,18,3,false); line(-12,-6,-12,-11);
            line(-12,-11,-4,-11); line(-4,-11,0,-7); line(-12,-2,12,-2); break;
        case 31: dc->DrawEllipse(D2D1::Ellipse(pt(-2,-2),9*scale,9*scale),brush,2.5f*scale);
            line(5,5,12,12,2.5f); break;
    }
}
