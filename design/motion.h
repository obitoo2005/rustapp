// Finite duration position/velocity curve for the shell, and an analytical
// critically damped spring for direct manipulation. Times in milliseconds.
struct State { float value, velocity; };
extern "C" State travel(float from,float speed,float target,float duration,float t) noexcept {
    if(t>=duration) return {target,0};
    float u=sat(t/duration), a=1-u;
    float delta=target-from;
    float v=clamp(speed*duration,-3.f,3.f);
    // Carry momentum through reversals, with a short braking interval.
    float x=from+delta*u*u*(3-2*u)+v*u*a*a;
    float dx=(6*delta*u*a+v*a*(1-3*u))/duration;
    if(x<=0 || x>=1) dx=0;
    return {sat(x),dx};
}
extern "C" State follow(State before,float target,float dt,float frequency) noexcept {
    float offset=before.value-target;
    float a=before.velocity+frequency*offset;
    float decay=expf(-frequency*dt);
    float pos=(offset+dt*a)*decay;
    float speed=(before.velocity-frequency*dt*a)*decay;
    if(fabsf(pos)<.001f && fabsf(speed)<.0001f) return {target,0};
    return {target+pos,speed};
}

struct DockSlot { Rect icon, hit; };
extern "C" DockSlot dock_slot(int i,int count,float start,float h,float size,float cursor,float amount) noexcept {
    constexpr float gap=24;
    float pitch=size+17;
    float mid=start+8+pitch*(i+.5f)+(count>2 && i>=count-2 ? gap:0);
    float d=(mid-cursor)/pitch;
    float influence=expf(-.84f*d*d)*amount;
    float rise=min(size*.31f,16.f)*influence;
    float n=size+rise;
    float offset=d*expf(-.31f*d*d)*amount*min(15.f,size*.26f);
    // Stable hit regions prevent feedback when neighbours move aside.
    return {{mid+offset-n*.5f,h-21-n-rise*.29f,n,n},
            {mid-pitch*.5f,h-size-29,pitch,size+24}};
}
