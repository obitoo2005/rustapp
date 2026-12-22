// A shared native material palette. Components are drawn into the same target
// as text; the optical pass can then bend the actual content of a control.
enum Component { Tile, Primary, Neutral, Radio, Moon, Inactive, Sky, SwitchOn, SwitchOff, IslandCard, Preview };
extern "C" void component(ID2D1RenderTarget* dc,ID2D1SolidColorBrush* brush,
                          int kind,Rect b,int dark,float alpha) noexcept {
    uint32_t top=0, bottom=0;
    float opacity=1, radius=b.h*.5f, stroke=.18f, stroke_w=.75f, shadow=0.f;
    switch(kind) {
    case Tile:
        top=bottom=0xffffff; opacity=dark?.055f:.11f; radius=15; stroke=dark?.12f:.22f; stroke_w=.75f; break;
    case Primary: top=0x1e90ff; bottom=0x0066eb; stroke=.28f; stroke_w=.75f; shadow=.06f; break;
    case Neutral:
        top=dark?0x3a3e48:0xffffff; bottom=dark?0x2b2e37:0xf2f4f8; opacity=dark?.90f:.88f; stroke=dark?.14f:.10f; stroke_w=.75f; shadow=.04f; break;
    case Radio: top=0x28aaff; bottom=0x006ef5; stroke=.24f; stroke_w=.7f; break;
    case Moon: top=0x8d88ff; bottom=0x5b4ce0; stroke=.24f; stroke_w=.7f; break;
    case Inactive: top=dark?0x686c76:0xbec2ca; bottom=dark?0x4d515b:0x9da2ac; stroke=.18f; stroke_w=.65f; break;
    case Sky:
        top=dark?0x132238:0x1b66b1; bottom=dark?0x28486f:0x5da4dc; radius=20; stroke=dark?.16f:.24f; stroke_w=.75f; break;
    case SwitchOn: top=0x1e96ff; bottom=0x056ee8; stroke=.16f; stroke_w=.6f; break;
    case SwitchOff: top=dark?0x4b4f59:0xc5c9d2; bottom=dark?0x3e424b:0xb6bac4; stroke=dark?.14f:.08f; stroke_w=.6f; break;
    case IslandCard: top=0x222226; bottom=0x17171a; radius=16; stroke=.08f; stroke_w=.7f; break;
    case Preview: top=dark?0x1e212a:0xffffff; bottom=dark?0x14161e:0xeef1f7; radius=20; opacity=dark?.86f:.84f; stroke=dark?.18f:.45f; stroke_w=.8f; shadow=.10f; break;
    default:return;
    }
    auto area=[&](float offset,float dy) {
        return D2D1::RoundedRect(D2D1::RectF(b.x+offset,b.y+offset+dy,b.x+b.w-offset,b.y+b.h-offset+dy),
                                 max(0.f,radius-offset),max(0.f,radius-offset));
    };
    if(shadow>0) {
        for(int j=1;j<=3;j++) {
            brush->SetColor(D2D1::ColorF(0u,shadow*.22f*alpha));
            dc->DrawRoundedRectangle(area(-.35f*j,.5f*j),brush,1.1f);
        }
    }
    D2D1_GRADIENT_STOP colors[2]={{0,D2D1::ColorF(top,opacity*alpha)},{1,D2D1::ColorF(bottom,opacity*alpha)}};
    ID2D1GradientStopCollection* stops=nullptr;
    ID2D1LinearGradientBrush* gradient=nullptr;
    if(SUCCEEDED(dc->CreateGradientStopCollection(colors,2,D2D1_GAMMA_2_2,D2D1_EXTEND_MODE_CLAMP,&stops))) {
        dc->CreateLinearGradientBrush(D2D1::LinearGradientBrushProperties(
            D2D1::Point2F(b.x,b.y),D2D1::Point2F(b.x,b.y+b.h)),stops,&gradient);
        stops->Release();
    }
    if(gradient) {
        dc->FillRoundedRectangle(area(0,0),gradient);
        gradient->Release();
    } else {
        brush->SetColor(colors[0].color);
        dc->FillRoundedRectangle(area(0,0),brush);
    }
    uint32_t rimColor=(kind==Neutral && !dark) ? 0x161926u : (kind==Tile && !dark ? 0x1a1e2cu : 0xffffffu);
    brush->SetColor(D2D1::ColorF(rimColor,stroke*alpha));
    dc->DrawRoundedRectangle(area(.375f,0),brush,stroke_w);
}
