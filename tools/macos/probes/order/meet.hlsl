// The program of `order.exe meet` (src/main.rs): how the host waves of a thread group count themselves in the
// layer's lane-pair form of a console wave64 program (`pair_lanes` of crates/larp-shader/src/emit/bitcode/pairs.rs):
// every thread stores zero to a word of the group's memory, the group meets at a barrier, every thread adds to the
// word atomically (64 if it is its wave's lane 0, else 0), and the wave takes what its lane 0 found as the number of
// its first console lane. Each wave must come away with another multiple of 64.
//   dxc -T cs_6_6 -E main -D THREADS=128 -Fo meet128.dxil meet.hlsl    (also 64 and 256; -D PIN for [WaveSize(32)])
#ifndef THREADS
#define THREADS 128
#endif
RWStructuredBuffer<uint> results : register(u0);
groupshared uint lds[1];

#ifdef PIN
[WaveSize(32)]
#endif
[numthreads(THREADS, 1, 1)]
void main(uint3 group : SV_GroupID, uint gi : SV_GroupIndex) {
    uint lane = WaveGetLaneIndex();
    lds[0] = 0u;
    GroupMemoryBarrierWithGroupSync();
    uint add = lane == 0u ? 64u : 0u;
    uint old;
    InterlockedAdd(lds[0], add, old);
    uint base = WaveReadLaneFirst(old);
    results[group.x * THREADS + gi] = base | (lane << 16u) | (WaveGetLaneCount() << 24u);
}
