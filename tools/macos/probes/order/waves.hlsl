// How the host groups a thread group's threads into waves (order.exe `waves`): every thread
// says its lane, its wave's lane count, and what the wave operations see from where it stands.
// Twelve words a thread. Built three times, for groups of 64x1, 8x8 and 16x16 threads:
//   dxc -T cs_6_0 -E main -D TX=64 -D TY=1 -Fo waves64.dxil waves.hlsl      (and 8, 8; 16, 16)
RWStructuredBuffer<uint> results : register(u0);
#ifndef TX
#define TX 64
#define TY 1
#endif
[numthreads(TX, TY, 1)]
void main(uint3 group : SV_GroupID, uint index : SV_GroupIndex) {
    uint at = (group.x * (TX * TY) + index) * 12;
    uint4 ballot = WaveActiveBallot(true);
    results[at + 0] = WaveGetLaneIndex();
    results[at + 1] = WaveGetLaneCount();
    results[at + 2] = WaveReadLaneFirst(index);
    results[at + 3] = WavePrefixCountBits(true);
    results[at + 4] = WaveActiveCountBits(true);
    results[at + 5] = ballot.x;
    results[at + 6] = WaveActiveMin(index);
    results[at + 7] = WaveActiveMax(index);
    // Inside a branch half of the threads take: who is active with an odd thread?
    results[at + 8] = 0xffffffff;
    results[at + 9] = 0xffffffff;
    if ((index & 1) == 1) {
        results[at + 8] = WaveActiveCountBits(true);
        results[at + 9] = WaveReadLaneFirst(index);
    }
    // And behind a group barrier, as the layer's 32-lane forms wait: the same wave as before?
    GroupMemoryBarrierWithGroupSync();
    results[at + 10] = WaveReadLaneFirst(index);
    results[at + 11] = WaveActiveCountBits(true);
}
