#include "nymi/reference.hpp"
#include <chrono>
#include <fstream>
#include <iostream>
using namespace nymi;
int main(int argc,char** argv) {
    if(argc!=2) { std::cerr<<"usage: nymi_core_demo output.ppm\n"; return 2; }
    std::vector<Clip> clips;
    for(std::uint32_t i=0;i<10000;++i) { Frame start=(i*17)%5900; clips.push_back({i,start,start+100,static_cast<int>(i%12)}); }
    Cursor c(Timeline(6000,clips));
    auto start=std::chrono::steady_clock::now(); std::uint64_t count=0;
    for(Frame f=0;f<6000;++f) count+=c.seek(f).size();
    auto ms=std::chrono::duration<double,std::milli>(std::chrono::steady_clock::now()-start).count();
    Surface s(320,180);
    Scene scene(Timeline(2,{{1,0,2,0},{2,1,2,1}}),{{1,Texture(1,1,{{255,80,40,255}})},{2,Texture(1,1,{{50,180,240,150}})}},{{1,{1,{24,24,140,100},false}},{2,{2,{100,70,180,80},false}}});
    scene.render(1,s,{24,32,48,255});
    std::ofstream file(argv[1],std::ios::binary); file<<"P6\n320 180\n255\n";
    for(auto p:s.pixels()) { file.put(static_cast<char>(p.r)); file.put(static_cast<char>(p.g)); file.put(static_cast<char>(p.b)); }
    if(!file) return 1;
    std::cout<<"timeline-only: 6000 frames, 10000 clips, "<<count<<" active clip visits, "<<ms<<" ms\n";
}
