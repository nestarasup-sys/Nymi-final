#pragma once
#include <algorithm>
#include <cstdint>
#include <map>
#include <set>
#include <stdexcept>
#include <utility>
#include <vector>

namespace nymi {
using Frame = std::uint32_t;
inline constexpr Frame max_frames = 1'000'000;
// Exact compatibility clock. Other frame rates are a future versioned contract.
inline std::uint64_t audio_sample(Frame frame) {
    if (frame > max_frames) throw std::out_of_range("frame limit");
    return std::uint64_t{frame} * 1600;
}
struct Clip { std::uint32_t id; Frame begin, end; std::int32_t layer; };
using DrawKey = std::pair<std::int32_t, std::uint32_t>;
struct Event { Frame at; bool start; DrawKey key; };

// Immutable event index: half-open ranges; no per-frame copies of the timeline.
class Timeline {
    Frame duration_;
    std::vector<Event> events_;
public:
    Timeline(Frame duration, const std::vector<Clip>& clips) : duration_(duration) {
        if (!duration || duration > max_frames || clips.size() > 1'000'000)
            throw std::invalid_argument("timeline limits");
        std::set<std::uint32_t> ids;
        events_.reserve(clips.size() * 2);
        for (auto c : clips) {
            if (c.begin >= c.end || c.end > duration || !ids.insert(c.id).second)
                throw std::invalid_argument("invalid or duplicate clip");
            events_.push_back({c.begin, true, {c.layer, c.id}});
            events_.push_back({c.end, false, {c.layer, c.id}});
        }
        std::sort(events_.begin(), events_.end(), [](const Event& a, const Event& b) {
            if (a.at != b.at) return a.at < b.at;
            if (a.start != b.start) return !a.start;
            return a.key < b.key;
        });
    }
    Frame duration() const noexcept { return duration_; }
    const std::vector<Event>& events() const noexcept { return events_; }
};
// Own the index to avoid a dangling reference. Sequential traversal is incremental;
// reverse/random seek replays events (a known limitation of this reference).
class Cursor {
    Timeline timeline_;
    std::set<DrawKey> active_;
    std::size_t next_ = 0;
    Frame frame_ = 0;
public:
    explicit Cursor(Timeline timeline) : timeline_(std::move(timeline)) {}
    const std::set<DrawKey>& seek(Frame frame) {
        if (frame >= timeline_.duration()) throw std::out_of_range("frame outside timeline");
        if (frame < frame_) { active_.clear(); next_ = 0; }
        const auto& events = timeline_.events();
        while (next_ < events.size() && events[next_].at <= frame) {
            const auto& e = events[next_++];
            if (e.start) active_.insert(e.key); else active_.erase(e.key);
        }
        frame_ = frame;
        return active_;
    }
};
struct Pixel { std::uint8_t r, g, b, a; bool operator==(const Pixel&) const = default; };
inline std::uint8_t mul255(unsigned a, unsigned b) { return static_cast<std::uint8_t>((a*b+127)/255); }
inline Pixel premultiply(Pixel p) { return {mul255(p.r,p.a),mul255(p.g,p.a),mul255(p.b,p.a),p.a}; }
// Premultiplied RGBA8, source-over in encoded color space; not a final color policy.
inline Pixel over(Pixel src, Pixel dst) {
    const unsigned k = 255-src.a;
    return {static_cast<std::uint8_t>(src.r+mul255(dst.r,k)), static_cast<std::uint8_t>(src.g+mul255(dst.g,k)),
            static_cast<std::uint8_t>(src.b+mul255(dst.b,k)), static_cast<std::uint8_t>(src.a+mul255(dst.a,k))};
}
struct Rect { std::int32_t x,y,w,h; };
class Texture {
    std::uint32_t w_, h_;
    std::vector<Pixel> pixels_;
public:
    Texture(std::uint32_t w, std::uint32_t h, std::vector<Pixel> straight) : w_(w), h_(h), pixels_(std::move(straight)) {
        if (!w || !h || std::uint64_t{w}*h > 16'777'216 || pixels_.size()!=std::uint64_t{w}*h)
            throw std::invalid_argument("texture limits or size");
        for (auto& p:pixels_) p=premultiply(p);
    }
    std::uint32_t width() const noexcept { return w_; }
    std::uint32_t height() const noexcept { return h_; }
    Pixel pixel(std::uint32_t x,std::uint32_t y) const { return pixels_.at(std::size_t{y}*w_+x); }
};
class Surface {
    std::uint32_t w_,h_;
    std::vector<Pixel> pixels_;
public:
    Surface(std::uint32_t w,std::uint32_t h) : w_(w),h_(h) {
        if (!w || !h || std::uint64_t{w}*h > 16'777'216) throw std::invalid_argument("surface limits");
        pixels_.resize(std::size_t{w}*h);
    }
    void clear(Pixel straight) { std::fill(pixels_.begin(),pixels_.end(),premultiply(straight)); }
    void draw(Rect r,Pixel straight) {
        if (r.w <= 0 || r.h <= 0 || straight.a == 0) return;
        const auto x0=std::max<std::int64_t>(0,r.x), y0=std::max<std::int64_t>(0,r.y);
        const auto x1=std::min<std::int64_t>(w_,std::int64_t{r.x}+r.w), y1=std::min<std::int64_t>(h_,std::int64_t{r.y}+r.h);
        const auto p=premultiply(straight);
        for (auto y=y0;y<y1;++y) for(auto x=x0;x<x1;++x) {
            auto& dst=pixels_[static_cast<std::size_t>(y)*w_+static_cast<std::size_t>(x)];
            dst=p.a==255?p:over(p,dst);
        }
    }
    // Deterministic nearest-neighbor reference; no filtering or color conversion yet.
    void sprite(Rect r,const Texture& texture,bool flip_x=false) {
        if(r.w<=0 || r.h<=0) return;
        const auto x0=std::max<std::int64_t>(0,r.x), y0=std::max<std::int64_t>(0,r.y);
        const auto x1=std::min<std::int64_t>(w_,std::int64_t{r.x}+r.w), y1=std::min<std::int64_t>(h_,std::int64_t{r.y}+r.h);
        for(auto y=y0;y<y1;++y) for(auto x=x0;x<x1;++x) {
            auto sx=static_cast<std::uint32_t>((x-r.x)*texture.width()/r.w);
            auto sy=static_cast<std::uint32_t>((y-r.y)*texture.height()/r.h);
            if(flip_x) sx=texture.width()-1-sx;
            auto& dst=pixels_[static_cast<std::size_t>(y)*w_+static_cast<std::size_t>(x)];
            dst=over(texture.pixel(sx,sy),dst);
        }
    }
    const std::vector<Pixel>& pixels() const noexcept { return pixels_; }
};
struct Sprite { std::uint32_t texture; Rect rect; bool flip_x=false; };
// Same entry point for preview and offscreen export. Missing bindings fail loudly.
class Scene {
    Cursor cursor_;
    std::map<std::uint32_t,Texture> textures_;
    std::map<std::uint32_t,Sprite> sprites_;
public:
    Scene(Timeline timeline,std::map<std::uint32_t,Texture> textures,std::map<std::uint32_t,Sprite> sprites)
        : cursor_(timeline),textures_(std::move(textures)),sprites_(std::move(sprites)) {
        for(const auto& e:timeline.events()) if(e.start) {
            auto i=sprites_.find(e.key.second);
            if(i==sprites_.end() || !textures_.contains(i->second.texture)) throw std::invalid_argument("missing sprite binding");
        }
    }
    void render(Frame f,Surface& target,Pixel background) {
        const auto& active=cursor_.seek(f);
        target.clear(background);
        for(auto [layer,id]:active) { (void)layer; const auto& s=sprites_.at(id); target.sprite(s.rect,textures_.at(s.texture),s.flip_x); }
    }
};
} // namespace nymi
