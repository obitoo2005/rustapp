// A shared native material palette. Components are drawn into the same target
// as text; the optical pass can then bend the actual content of a control.
enum Component { Tile, Primary, Neutral, Radio, Moon, Inactive, Sky, SwitchOn, SwitchOff, IslandCard, Preview };
extern "C" void component(ID2D1RenderTarget* dc,ID2D1SolidColorBrush* brush,
                          int kind,Rect b,int dark,float alpha) noexcept {
    uint32_t top=0, bottom=0;
    float opacity=1, radius=b.h*.5f, stroke=.25f, shadow=.1f;
    switch(kind) {
    case Tile:
        top=bottom=0xffffff; opacity=dark?.045f:.09f; radius=22; shadow=.055f; stroke=.14f; break;
    case Primary: top=0x168eff; bottom=0x0065eb; stroke=.42f; break;
    case Neutral:
        top=dark?0x404044:0xffffff; bottom=dark?0x29292e:0xe9edf4; opacity=.92f; break;
    case Radio: top=0x24afff; bottom=0x0071ff; break;
    case Moon: top=0x9692ff; bottom=0x5648df; break;
    case Inactive: top=dark?0x787a81:0xb6b7bc; bottom=dark?0x505057:0x87898f;break;
    case Sky:
        top=dark?0x0e2140:0x07569f; bottom=dark?0x244974:0x4596cd; radius=26; break;
    case SwitchOn: top=0x21abff; bottom=0x0572f2;break;
    case SwitchOff: top=0x55555b; bottom=0x3a3a3f;break;
    case IslandCard: top=0x242426;bottom=0x18181b;radius=20;stroke=.095f;shadow=0;break;
    case Preview: top=dark?0x26262d:0xffffff;bottom=dark?0x111119:0xe6eaf4;radius=30;opacity=.81f;break;
    default:return;
    }
    auto area=[&](float offset,float dy) {
        return D2D1::RoundedRect(D2D1::RectF(b.x+offset,b.y+offset+dy,b.x+b.w-offset,b.y+b.h-offset+dy),
                                 radius-offset,radius-offset);
    };
    if(shadow>0) {
        for(int j=1;j<=4;j++) {
            brush->SetColor(D2D1::ColorF(0u,shadow*.32f*alpha));
            dc->DrawRoundedRectangle(area(-.45f*j,.56f*j),brush,1.4f);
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
    brush->SetColor(D2D1::ColorF(kind==Tile && !dark?0x191c2au:0xffffffu,stroke*alpha));
    dc->DrawRoundedRectangle(area(.4f,0),brush,.85f);
    if(kind==Tile) {
        brush->SetColor(D2D1::ColorF(0xffffffu,.11f*alpha));
        dc->DrawRoundedRectangle(area(1.15f,0),brush,.72f);
    }
}
