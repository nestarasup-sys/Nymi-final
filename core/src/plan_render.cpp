#include "nymi/reference.hpp"
#include <array>
#include <bit>
#include <fstream>
#include <iostream>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif
using namespace nymi;
static std::uint32_t word(std::istream& in) {
    std::array<unsigned char,4> a{};
    if(!in.read(reinterpret_cast<char*>(a.data()),4)) throw std::runtime_error("truncated plan");
    return std::uint32_t(a[0]) | std::uint32_t(a[1])<<8 | std::uint32_t(a[2])<<16 | std::uint32_t(a[3])<<24;
}
static Pixel pixel(std::uint32_t n) { return {std::uint8_t(n),std::uint8_t(n>>8),std::uint8_t(n>>16),std::uint8_t(n>>24)}; }
int main(int argc,char** argv) try {
    if(argc!=2) throw std::runtime_error("usage: nymi_plan_render plan.nmp > frames.rgba");
#ifdef _WIN32
    if(_setmode(_fileno(stdout),_O_BINARY)==-1) throw std::runtime_error("binary stdout");
#endif
    std::ifstream in(argv[1],std::ios::binary);
    if(!in || word(in)!=0x31504d4e) throw std::runtime_error("invalid NMP1 plan");
    const auto w=word(in),h=word(in),frames=word(in),tw=word(in),th=word(in),tc=word(in);
    const auto bg=pixel(word(in));
    if(!w||!h||w>4096||h>4096||!frames||frames>600||!tw||!th||tw>512||th>512||!tc||tc>64||std::uint64_t(tw)*th*tc>4'194'304)
        throw std::runtime_error("plan limits");
    std::vector<Texture> textures;
    for(unsigned t=0;t<tc;++t) {
        std::vector<Pixel> p; p.reserve(std::size_t(tw)*th);
        for(unsigned i=0;i<tw*th;++i) p.push_back(pixel(word(in)));
        textures.emplace_back(tw,th,std::move(p));
    }
    Surface s(w,h);
    static_assert(sizeof(Pixel)==4);
    for(unsigned f=0;f<frames;++f) {
        auto count=word(in); if(count>256) throw std::runtime_error("too many sprites");
        s.clear(bg);
        for(unsigned i=0;i<count;++i) {
            const auto x=std::bit_cast<std::int32_t>(word(in)),y=std::bit_cast<std::int32_t>(word(in));
            const auto rw=word(in),rh=word(in),t=word(in),flip=word(in);
            if(x< -32768||x>32768||y< -32768||y>32768||!rw||!rh||rw>16384||rh>16384||t>=tc||flip>1)
                throw std::runtime_error("invalid sprite");
            s.sprite({x,y,static_cast<int>(rw),static_cast<int>(rh)},textures.at(t),flip!=0);
        }
        const auto& p=s.pixels();
        if(!std::cout.write(reinterpret_cast<const char*>(p.data()),static_cast<std::streamsize>(p.size()*4))) throw std::runtime_error("output failed");
    }
    if(in.peek()!=std::char_traits<char>::eof()) throw std::runtime_error("trailing bytes");
    std::cout.flush(); return std::cout?0:1;
} catch(const std::exception& e) { std::cerr<<e.what()<<'\n'; return 1; }
