// The program of `order.exe shared` (src/main.rs): a group's shared memory across group barriers, as the layer's
// replacement of the cascade shadow program uses it to give a console wave of 64 one answer on a host of 32 lanes
// (`wave_flags` of shaders/replace/191ecaed66eea3b1.compute.hlsl): the first eight threads clear eight words, a
// barrier, some threads set their console wave's word, a barrier, every thread reads its wave's word. Which waves
// are to have their word set comes from the group's number (bit k: wave k), the setting thread's place too.
//   dxc -T cs_6_0 -E main -Fo shared.dxil shared.hlsl      (ORDERTEST_DXIL names the folder)
RWStructuredBuffer<uint> results : register(u0);
groupshared uint wave_flags[8];

[numthreads(256, 1, 1)]
void main(uint3 group : SV_GroupID, uint gi : SV_GroupIndex) {
    uint g = group.x;
    uint wave = gi >> 6u;
    if (gi < 8u) wave_flags[gi] = 0u;
    GroupMemoryBarrierWithGroupSync();
    // First round: one thread of a wave sets, where the group's number says so.
    bool live = ((gi * 2654435761u) >> 28u) != 0u;            // a sixteenth of the threads are not live
    bool vcc = (gi & 63u) == ((g * 7u + wave * 13u) & 63u) && ((g >> wave) & 1u) != 0u;
    if (vcc) wave_flags[0u * 4u + wave] = 1u;
    GroupMemoryBarrierWithGroupSync();
    bool any0 = wave_flags[0u * 4u + wave] != 0u;
    // Second round, in the other four words: only live threads set, and the setter is another thread.
    uint x = 0u;
    if (live) {
        for (uint k = 0u; k < (gi & 7u); k++) x = x * 1664525u + 1013904223u;   // lanes arrive apart
    }
    bool vcc1 = live && (gi & 63u) == ((g * 11u + wave * 5u + 1u) & 63u) && ((g >> (wave + 4u)) & 1u) != 0u;
    if (vcc1) wave_flags[1u * 4u + wave] = 1u;
    GroupMemoryBarrierWithGroupSync();
    bool any1 = wave_flags[1u * 4u + wave] != 0u;
    results[g * 256u + gi] = (any0 ? 1u : 0u) | (any1 ? 2u : 0u) | (live ? 4u : 0u) | ((x & 1u) << 3u);
}
