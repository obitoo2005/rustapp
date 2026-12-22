// Direct2D primitives shared by the quick panel and the matte Island.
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
    }
}
