// Local diagnostic only: no identifiers, paths, registry, or telemetry.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <dxgi1_6.h>
#include <wrl/client.h>
#include <cstdint>
#include <iostream>
#include <string>
using Microsoft::WRL::ComPtr;
static std::string utf8(const wchar_t* value) {
    const int n=WideCharToMultiByte(CP_UTF8,0,value,-1,nullptr,0,nullptr,nullptr);
    if(n<=0)return {};
    std::string out(static_cast<size_t>(n),'\0');
    if(!WideCharToMultiByte(CP_UTF8,0,value,-1,out.data(),n,nullptr,nullptr))return {};
    out.pop_back();return out;
}
static void quoted(const std::string& s){
    std::cout<<'"';
    for(unsigned char c:s){if(c=='"'||c=='\\')std::cout<<'\\'<<c;else if(c>=32)std::cout<<c;}
    std::cout<<'"';
}
int main(){
    ComPtr<IDXGIFactory1> factory;
    if(FAILED(CreateDXGIFactory1(IID_PPV_ARGS(&factory)))){std::cerr<<"DXGI factory failed\n";return 1;}
    std::cout<<"{\"scope\":\"DXGI adapter capacity and this probe process budget, not Nymi usage\",\"adapters\":[";
    bool first=true;
    for(UINT i=0;;++i){
        ComPtr<IDXGIAdapter1> adapter;HRESULT hr=factory->EnumAdapters1(i,&adapter);
        if(hr==DXGI_ERROR_NOT_FOUND)break;
        if(FAILED(hr))return 2;
        DXGI_ADAPTER_DESC1 d{};if(FAILED(adapter->GetDesc1(&d)))return 3;
        if(!first)std::cout<<',';first=false;
        std::cout<<"{\"name\":";quoted(utf8(d.Description));
        std::cout<<",\"vendor\":"<<d.VendorId<<",\"software\":"<<((d.Flags&DXGI_ADAPTER_FLAG_SOFTWARE)?"true":"false")
            <<",\"dedicated_video_bytes\":"<<static_cast<uint64_t>(d.DedicatedVideoMemory)
            <<",\"shared_system_bytes\":"<<static_cast<uint64_t>(d.SharedSystemMemory);
        ComPtr<IDXGIAdapter3> a3;DXGI_QUERY_VIDEO_MEMORY_INFO m{};
        if(SUCCEEDED(adapter.As(&a3))&&SUCCEEDED(a3->QueryVideoMemoryInfo(0,DXGI_MEMORY_SEGMENT_GROUP_LOCAL,&m))){
            std::cout<<",\"local_budget_bytes\":"<<m.Budget<<",\"probe_process_local_usage_bytes\":"<<m.CurrentUsage;
        }else std::cout<<",\"local_budget_bytes\":null,\"probe_process_local_usage_bytes\":null";
        std::cout<<'}';
    }
    std::cout<<"]}\n";return 0;
}
