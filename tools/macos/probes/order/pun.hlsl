// The program of `order.exe pun` (src/main.rs): what a typed buffer view of unsigned integers gives a program that
// declares it as floats, which is how the layer's translation reads and stores a title's packed words (a tile's place
// and flags, `typed_rw_x` and `typed_rw_store` of shaders/replace), and what atomic operations on such a view do.
// Compiled twice into the folder ORDERTEST_DXIL names:
//   dxc -T cs_6_0 -E main -D VIEW=float4 -Fo pun-float4.dxil pun.hlsl     (as the translation declares the view)
//   dxc -T cs_6_0 -E main -D VIEW=uint -D ATOMICS -Fo pun-uint.dxil pun.hlsl   (as the view's format is)
#ifndef VIEW
#define VIEW float4
#endif
#define N 256u
#define SHARED (3u * N)

RWBuffer<VIEW> words : register(u0);
RWStructuredBuffer<uint> results : register(u1);
StructuredBuffer<uint> patterns : register(t0);

uint as_word(float4 v) { return asuint(v.x); }
uint as_word(uint v) { return v; }
void as_view(uint w, out float4 v) { v = asfloat(uint4(w, w, w, w)); }
void as_view(uint w, out uint v) { v = w; }

uint load(uint i) { return as_word(words[i]); }
void store(uint i, uint w) { VIEW v; as_view(w, v); words[i] = v; }

[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint i = id.x;
    if (i < N) {
        // What a load gives of a word the processor put there.
        results[i] = load(i);
        // What a store leaves of a word that came as an integer.
        store(N + i, patterns[i]);
        // A mark as the cascade shadow program makes it: load, bit 14, store.
        store(2u * N + i, load(2u * N + i) | 0x4000u);
        // What the thread loads of its own store.
        results[N + i] = load(N + i);
    }
#ifdef ATOMICS
    // Every thread of the dispatch: one count, bits of four words, and a place in a list taken by a count.
    InterlockedAdd(words[SHARED], 1u);
    InterlockedOr(words[SHARED + 1u + (i & 3u)], 1u << ((i >> 2u) & 31u));
    uint slot;
    InterlockedAdd(words[SHARED + 8u], 1u, slot);
    words[SHARED + 16u + slot] = i | 0x80000000u;
    InterlockedMax(words[SHARED + 9u], i);
#endif
}
