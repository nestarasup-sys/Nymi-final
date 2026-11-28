#include "nymi/reference.hpp"
#include <iostream>
#include <random>
#include <string>
using namespace nymi;
void check(bool ok,const char* message) { if(!ok) throw std::runtime_error(message); }
template<class F> void rejects(F f) { try { f(); } catch(const std::exception&) { return; } throw std::runtime_error("expected rejection"); }
int main() {
    check(audio_sample(0)==0 && audio_sample(6000)==9'600'000,"clock");
    rejects([]{ audio_sample(max_frames+1); });
    rejects([]{ Timeline(0,{}); });
    rejects([]{ Timeline(10,{{1,0,0,0}}); });
    rejects([]{ Timeline(10,{{1,0,11,0}}); });
    rejects([]{ Timeline(10,{{1,0,2,0},{1,3,5,0}}); });
    Cursor c(Timeline(10,{{2,0,3,1},{1,3,8,1},{3,1,7,0}}));
    check(c.seek(0)==std::set<DrawKey>{{1,2}},"frame zero");
    check(c.seek(3)==std::set<DrawKey>{{0,3},{1,1}},"end-exclusive and layer order");
    check(c.seek(9).empty(),"empty tail");
    check(c.seek(1)==std::set<DrawKey>{{0,3},{1,2}},"reverse seek");
    rejects([&]{ c.seek(10); });
    std::mt19937 rng(42); std::vector<Clip> clips;
    for(std::uint32_t id=0;id<500;++id) { Frame start=static_cast<Frame>(rng()%1000); clips.push_back({id,start,std::min<Frame>(1000,start+1+static_cast<Frame>(rng()%70)),static_cast<int>(rng()%8)}); }
    Cursor indexed(Timeline(1000,clips));
    for(int i=0;i<2000;++i) { Frame f=static_cast<Frame>(rng()%1000); std::set<DrawKey> oracle; for(auto clip:clips) if(clip.begin<=f && f<clip.end) oracle.insert({clip.layer,clip.id}); check(indexed.seek(f)==oracle,"random seek oracle"); }
    check(premultiply({255,100,0,128})==Pixel{128,50,0,128},"premultiply");
    check(over({0,0,0,0},{10,20,30,255})==Pixel{10,20,30,255},"transparent");
    Surface s(2,2); s.clear({0,0,255,255}); s.draw({-1,-1,2,2},{255,0,0,128});
    check(s.pixels()[0]==Pixel{128,0,127,255} && s.pixels()[1]==Pixel{0,0,255,255},"blend and clipping");
    s.draw({INT32_MAX,INT32_MAX,INT32_MAX,INT32_MAX},{255,255,255,255});
    s.draw({0,0,2,2},{0,0,0,0}); check(s.pixels()[0]==Pixel{128,0,127,255},"offscreen/transparent");
    rejects([]{ Surface(0,2); }); rejects([]{ Surface(UINT32_MAX,UINT32_MAX); });
    rejects([]{ Texture(2,2,{{0,0,0,0}}); });
    Texture stripe(2,1,{{255,0,0,255},{0,255,0,255}});
    Surface dst(4,1); dst.clear({0,0,0,255}); dst.sprite({-1,0,4,1},stripe,true);
    check(dst.pixels()[0]==Pixel{0,255,0,255} && dst.pixels()[1]==Pixel{255,0,0,255} && dst.pixels()[3]==Pixel{0,0,0,255},"sprite scale flip clip");
    rejects([]{ Scene(Timeline(2,{{1,0,2,0}}),{},{}); });
    Scene scene(Timeline(3,{{1,0,2,0},{2,1,3,1}}),{{1,stripe},{2,Texture(1,1,{{0,0,255,128}})}},{{1,{1,{0,0,2,1},false}},{2,{2,{0,0,1,1},false}}});
    Surface preview(2,1),exported(2,1);
    scene.render(1,preview,{0,0,0,255}); scene.render(2,exported,{0,0,0,255}); scene.render(1,exported,{0,0,0,255});
    check(preview.pixels()==exported.pixels() && preview.pixels()[0]==Pixel{127,0,128,255},"common frame path and layer order");
    scene.render(2,exported,{0,0,0,255}); check(exported.pixels()[1]==Pixel{0,0,0,255},"clip expired");
    std::cout<<"core checks passed (including 2000 randomized seek comparisons)\n";
}
