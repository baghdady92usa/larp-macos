// The entries of `by_hash::CODE_ON_METAL`: data only, read by the code there (which says what
// an entry means); not part of the translator's identity (`crate::sources`): each
// program's cache key takes what applies to it (`crate::emit::rules_for`).
&[
    // CS_ShadowTileClassify (9991e29feaa26e3e): the rejection of a tile by the min/max atlas
    // of its shadow cascade is passed over.
    //
    // The classifier gives each tile of 16 x 16 pixels to one of the eighteen
    // CS_ShadowRenderTiled* programs, or to none. From 0x1898 it has an optional test for a
    // tile whose cascade it has chosen: it projects the tile into that cascade, takes
    // lod = ceil(log2(footprint)) from the atlas view's size, samples the min/max atlas of
    // the cascades four times at that level (0x1a80..0x1aa4, `image_sample_l`, the 256 x 1024
    // R16G16 texture CS_ComputeMinMax, CS_MinMaxDilate* and CS_MinMaxGenerateMipMaps make
    // from the shadow maps), takes the greatest and clears the tile's seed where the tile lies
    // behind it (0x1acc..0x1ae0): a tile every occluder shadows needs no program.
    //
    // Under Apple's D3DMetal that test rejects tiles the sun lights: around the nearest
    // cascade's footprint (which has its own exemption and is right) lies a ring of tiles
    // no program renders, so they keep the cleared mask, black, in whole tiles with stepped
    // edges; beyond the ring the picture is right again. Seen as dark squares on sunlit
    // ground, roofs and plants at high sun (docs/macos.md 7.7). Found, with the cause and
    // this replacement, by 6e656f73 on a Mac mini M4 Pro (larpcity/larp issue 4979), and seen
    // the same way here on an M4 Max: with the tile programs' outputs dumped, the black
    // tiles are on no list; with this row every sunlit tile is rendered and the real shadows
    // are as before.
    //
    // The word at 0x1898, `s_cbranch_execz` to 0x1ae4 (0xBF880092), becomes `s_branch` to the
    // same place: every lane passes the test over. The cost is that tiles the test would
    // rightly drop are rendered too (they come out shadowed, as the cleared mask has them).
    // What is wrong in the atlas the test reads is not known: its coarser levels are the
    // suspect (CS_MinMaxGenerateMipMaps builds each from `v_readlane_b32` of lanes 0, 4, 32
    // and 36 of a wave of 64). When that is right this row goes.
    Code { len: 11_072, fnv: 0xc76d_ec7e_ee91_9276, from: 0x1898, to: 0x189c, words: &[0xBF82_0092], every_host: false },
]
