// The program of `order.exe waveops` (src/main.rs): the wave operations the layer's lane-pair form of a tiled shadow
// program is made of (`dx.op.waveAllTrue` some 360 times in one of them, ballots, `waveReadLaneAt`, `waveReadLaneFirst`,
// least and greatest of floats), each with an answer the processor can work out, at the top level, under a branch the
// whole wave takes, in a loop, and under a branch half the lanes take. One group is two waves of 32.
//   dxc -T cs_6_6 -E main -Fo waveops.dxil waveops.hlsl      (ORDERTEST_DXIL names the folder)
RWStructuredBuffer<uint> results : register(u0);
cbuffer C : register(b0) { uint nan_bits; uint zero; uint one; uint spare; };
#define WORDS 36u

[WaveSize(32)]
[numthreads(64, 1, 1)]
void main(uint3 group : SV_GroupID, uint gi : SV_GroupIndex) {
    uint g = group.x;
    uint lane = WaveGetLaneIndex();
    uint k = (g * 5u + 3u) & 31u;                       // the lane that differs in this group
    uint w[WORDS];
    w[0] = lane;
    w[1] = WaveActiveAllTrue(lane < 32u + zero) ? 1u : 0u;                  // 1
    w[2] = WaveActiveAllTrue(lane != k) ? 1u : 0u;                          // 0
    w[3] = WaveActiveAnyTrue(lane == k) ? 1u : 0u;                          // 1
    w[4] = WaveActiveAnyTrue(lane > 31u + zero) ? 1u : 0u;                  // 0
    uint4 ballot = WaveActiveBallot((lane + g) % 3u == 0u);
    w[5] = ballot.x;                                                        // the lanes with (lane + g) % 3 == 0
    uint value = lane * 7u + g * 1000u;
    w[6] = WaveReadLaneAt(value, firstbitlow(ballot.x | 0x80000000u));      // the first such lane's value
    w[7] = WaveReadLaneAt(value, (lane + 1u) & 31u);                        // the next lane's value
    w[8] = WaveReadLaneFirst(value);                                        // lane 0's value
    float f = lane == k ? -3.5 : (lane == ((k + 1u) & 31u) ? asfloat(0x80000000u) : (float)lane + 0.25);
    w[9] = asuint(WaveActiveMin(f));                                        // -3.5
    w[10] = asuint(WaveActiveMax(f));                                       // 31.25, or 30.25 where k or the lane after it is 31
    if ((g & 1u) != zero) {                                                 // the whole wave takes it or not
        w[11] = WaveActiveAllTrue(lane != k) ? 1u : 0u;                     // 0
    } else {
        w[11] = WaveActiveAllTrue(lane != 99u + zero) ? 3u : 2u;            // 3
    }
    uint bits = 0u;
    for (uint i = 0u; i < 3u + zero; i++) {                                 // a loop every lane makes three rounds of
        if (WaveActiveAllTrue(lane != ((k + i) & 31u))) bits |= 1u << i;
        if (WaveActiveAnyTrue(lane == ((k + i) & 31u))) bits |= 0x10u << i;
    }
    w[12] = bits;                                                           // 0x70
    if ((lane & 1u) != zero) {                                              // half the lanes
        w[13] = (WaveActiveAllTrue((lane & 1u) == 1u) ? 1u : 0u) | (WaveActiveCountBits(true) << 8u);   // 1 | 16 << 8
    } else {
        w[13] = (WaveActiveAllTrue((lane & 1u) == 0u) ? 1u : 0u) | (WaveActiveCountBits(true) << 8u);   // 1 | 16 << 8
    }
    w[14] = (WaveActiveAllTrue(lane < 32u + zero) ? 1u : 0u) | (WaveActiveCountBits(true) << 8u);       // 1 | 32 << 8
    float x = lane == k ? asfloat(nan_bits) : 1.0;
    w[15] = (WaveActiveAllTrue(x == x) ? 1u : 0u) | (WaveActiveAnyTrue(x != x) ? 2u : 0u);              // 2
    // The least and greatest of the lanes a mask keeps, written as the translation writes them: the others hold
    // +infinity for the least and -infinity for the greatest, put in as bits.
    bool kept = (lane & 3u) != (g & 3u);
    float v = (float)lane * 1.5 + (float)(g & 15u) * 0.125 - 7.0;
    w[16] = asuint(WaveActiveMin(asfloat(kept ? asuint(v) : 0x7f800000u)));                 // the least kept
    w[17] = asuint(WaveActiveMax(asfloat(kept ? asuint(v) : 0xff800000u)));                 // the greatest kept
    bool none = lane > 31u + zero;
    w[18] = asuint(WaveActiveMin(asfloat(none ? asuint(v) : 0x7f800000u)));                 // +infinity
    w[19] = asuint(WaveActiveMax(asfloat(none ? asuint(v) : 0xff800000u)));                 // -infinity
    bool only = lane == k;
    w[20] = asuint(WaveActiveMin(asfloat(only ? asuint(v) : 0x7f800000u)));                 // lane k's
    w[21] = asuint(WaveActiveMax(asfloat(only ? asuint(v) : 0xff800000u)));                 // lane k's
    // two halves as the lane pairs make them: one all +infinity, joined by min
    float a = WaveActiveMin(asfloat(kept ? asuint(v) : 0x7f800000u));
    float b = WaveActiveMin(asfloat(none ? asuint(v) : 0x7f800000u));
    w[22] = asuint(min(a, b));                                                              // the least kept
    float c = WaveActiveMax(asfloat(none ? asuint(v) : 0xff800000u));
    float d = WaveActiveMax(asfloat(kept ? asuint(v) : 0xff800000u));
    w[23] = asuint(max(c, d));                                                              // the greatest kept
    // One lane holds no number: the console's least and greatest pass it over (and so do D3D12's FMin and FMax).
    float q = lane == k ? asfloat(nan_bits) : v;
    w[24] = asuint(WaveActiveMin(q));                                                       // the least of the others
    w[25] = asuint(WaveActiveMax(q));                                                       // the greatest of the others
    float qa = lane == 0u ? asfloat(nan_bits) : v;                                          // the first lane holds none
    w[26] = asuint(WaveActiveMin(qa));
    w[27] = asuint(WaveActiveMax(qa));
    // Under a branch only some lanes take, lane 0 among them in one group of three: what the takers read of each
    // other. The console's first-lane read is of the first lane that is running; D3D12's wave operations are of
    // the active lanes.
    bool taker = (lane % 3u) == (g % 3u);
    w[28] = 0xdeadu; w[29] = 0xdeadu; w[30] = 0xdeadu; w[31] = 0xdeadu; w[32] = 0xdeadu; w[33] = 0xdeadu; w[34] = 0xdeadu; w[35] = 0xdeadu;
    if (taker != (zero != 0u)) {
        w[28] = WaveReadLaneFirst(value);                                                   // the first taker's value
        w[29] = WaveActiveBallot(true).x;                                                   // the takers
        w[30] = WaveActiveCountBits(true);                                                  // their number
        w[31] = asuint(WaveActiveMin(v));                                                   // the least of theirs
        w[32] = asuint(WaveActiveMax(v));                                                   // the greatest of theirs
        w[33] = (WaveActiveAllTrue((lane % 3u) == (g % 3u)) ? 1u : 0u) | (WaveActiveAnyTrue(lane == k) ? 2u : 0u);   // 1, and 2 if k takes
        w[34] = WaveActiveAllEqual(value) ? 1u : 0u;                                        // 0
        w[35] = WaveReadLaneAt(value, firstbitlow(WaveActiveBallot(lane > (g & 7u)).x | 0x80000000u));   // the first taker above g & 7
    }
    for (uint n = 0u; n < WORDS; n++) results[(g * 64u + gi) * WORDS + n] = w[n];
}
