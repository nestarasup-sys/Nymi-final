#include "nymi/reference.hpp"
#include <array>
#include <charconv>
#include <iostream>
#include <string_view>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif
using namespace nymi;
int main(int argc,char** argv) {
    Frame frames=0;
    if(argc!=2) { std::cerr<<"usage: nymi_render_lab frames > output.rgba\n"; return 2; }
    std::string_view arg(argv[1]);
    auto parsed=std::from_chars(arg.data(),arg.data()+arg.size(),frames);
    if(parsed.ec!=std::errc{} || parsed.ptr!=arg.data()+arg.size() || frames<1 || frames>600) {
        std::cerr<<"frames must be in [1,600]\n"; return 2;
    }
#ifdef _WIN32
    if(_setmode(_fileno(stdout),_O_BINARY)==-1) return 1;
#endif
    static_assert(sizeof(Pixel)==4);
    constexpr unsigned width=1920,height=1080,side=96,sprites_per_frame=48;
    std::map<std::uint32_t,Texture> textures;
    for(unsigned k=0;k<4;++k) {
        std::vector<Pixel> data;
        for(unsigned y=0;y<side;++y) for(unsigned x=0;x<side;++x) {
            unsigned d=std::min({x,y,side-1-x,side-1-y});
            auto alpha=static_cast<std::uint8_t>(std::min(220u,d*22));
            data.push_back({static_cast<std::uint8_t>(80+k*40),static_cast<std::uint8_t>(60+x*2),static_cast<std::uint8_t>(220-y),alpha});
        }
        textures.emplace(k,Texture(side,side,std::move(data)));
    }
    std::vector<Clip> clips; std::map<std::uint32_t,Sprite> sprites;
    clips.reserve(frames*sprites_per_frame);
    for(Frame f=0;f<frames;++f) for(unsigned i=0;i<sprites_per_frame;++i) {
        unsigned id=f*sprites_per_frame+i;
        int x=static_cast<int>((i*137+f*(3+i%5))%(width+128))-64;
        int y=static_cast<int>((i*83+f*(2+i%3))%(height+128))-64;
        clips.push_back({id,f,f+1,static_cast<int>(i)});
        sprites.emplace(id,Sprite{i%4,{x,y,128,128},i%2!=0});
    }
    Scene scene(Timeline(frames,clips),std::move(textures),std::move(sprites));
    Surface surface(width,height);
    for(Frame f=0;f<frames;++f) {
        scene.render(f,surface,{16,24,36,255});
        const auto& pixels=surface.pixels();
        std::cout.write(reinterpret_cast<const char*>(pixels.data()),static_cast<std::streamsize>(pixels.size()*sizeof(Pixel)));
        if(!std::cout) { std::cerr<<"frame output failed\n"; return 1; }
    }
    std::cout.flush();
    return std::cout?0:1;
}
