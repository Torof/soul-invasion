// The ground: one seamless top-down texture per terrain, projected onto
// the diamonds (docs/09-visual-production.md). Its four-metre repetition
// is broken by blending it with a sister image over soft noise and, where
// wanted, by laying it in shifted variants chosen by zones of noise. The
// textures are never turned: drawn with a slight three-quarter reading,
// a turned grass reads upside down, like a roof.
//
// Each terrain's canvas covers the rows of tiles it draws in its chunk
// (GroundBuild.rows_of); the ground index (GroundIndex) says, as a safety
// net and for the forest's spill, which tiles this terrain draws. The images
// are read with their mipmaps, one level sharper than the hardware would
// choose (SHARPEN): the diamonds squash the texture two to one, and the
// hardware's own level would blur it (D39).
shader_type canvas_item;

// The ground index, a pixel a tile: R the bits of the canvases drawing
// the tile, G the forest's nearness at its top corner (GroundIndex).
uniform sampler2D ground_index : filter_nearest, repeat_enable;
// This terrain's bit, and the tiles the index covers before it repeats.
uniform int index_bit = 1;
uniform float index_tiles = 640.0;
const int INDEX_FOREST = 2;
const int INDEX_WATERLOGGED = 8;
const int INDEX_FRINGE = 128;
// The images' derivatives are scaled by this: one mipmap level sharper.
const float SHARPEN = 0.5;

// The slopes (D44, the project lead's decisions of 13 and 14 November
// 2026): the ground is drawn flat; where it slopes, a slope is laid over
// it in two layers, by the one rule the lead validated on 14 November
// 2026 in the evening (slope_lit; the rules learnt are in
// content/ai-reserve/review/montagne-algo/REGLES-APPRISES.md, G and H).
// slope_index (HeightIndex): R and G the ground's rise along the map's x
// and y, in metres a tile, read over two tiles on either side; read
// between the tiles' middles. slopes_drawn: 0 the game's ground as it is
// (any world whose chunks carry no heights, D43: every branch below is
// then dead and the picture is what it was), 1 the slopes where the
// ground slopes, and the meadow at random offsets against repetition.
uniform sampler2D slope_index : filter_linear, repeat_enable;
uniform int slopes_drawn = 0;
// The two layers. The streaks (client/world/slope/slope_streaks.webp,
// drawn by a script: soft comets, wide at the lower left, thin point at
// the upper right, no tuft) carry the SENSE: their thin point goes toward
// the crest. The turf (client/world/slope/mountain_turf_1.webp … _5.webp,
// the lead's mountain grass drawn by our renderer, a family of tiles of
// the same grass in different patterns with a shared border band, so any
// tile lays beside any other without a seam; mountain_turf.md) carries
// the UP: its blades point up the screen, never down. Both are laid in
// canvas space, SLOPE_STREAK_PX and slope_turf_px a repetition, the turf
// toned by slope_tint (a dial of the look, ChunkView.SLOPE_LOOK).
// The turf is a texture array (ChunkView builds it at load from the
// tiles): one layer a tile, chosen per CELL of the turf's repetition so
// the ground reads uniform, not repeated (slope_turf_variant). The array
// has slope_turf_angles rows of slope_turf_variants tiles, one row a
// crest angle (the same grass, its crests climbing at 20, 32, 43 or 55
// degrees; the lead's choice of 16 November 2026), and the cell's
// steepness chooses the row (slope_turf_row): layer = angle *
// slope_turf_variants + variant. With one tile (variants 1, angles 1)
// every cell reads layer 0 and the picture is the single texture's,
// pixel for pixel.
uniform sampler2D slope_streaks : repeat_enable, filter_linear_mipmap;
uniform sampler2DArray slope_turf_set : repeat_enable, filter_linear_mipmap_anisotropic;
uniform int slope_turf_variants = 1;
uniform int slope_turf_angles = 1;
// The row for a cell: its steepness s (metres a tile, read at the
// cell's middle so the whole cell lays one tile) gives the crest's angle
// slope_angle_first + slope_angle_per_metre * s degrees, bounded to
// slope_angle_last, and the row is the nearest of the slope_turf_angles
// rows drawn evenly from first to last. slope_angle_per_metre is the
// lead's dial (ChunkView.SLOPE_LOOK; the developer overlay's Page Up
// and Page Down): where the first row ends and the last begins.
uniform float slope_angle_first = 20.0;
uniform float slope_angle_last = 55.0;
uniform float slope_angle_per_metre = 60.0;
const float SLOPE_STREAK_PX = 768.0;
uniform vec3 slope_tint : source_color = vec3(0.94, 1.02, 0.92);
// The look's dials (ChunkView.SLOPE_LOOK sets them, so another biome can
// change them without touching the shader): a side whose crest lies
// below (the ground rising toward the viewer) has its streaks turned by
// slope_break_turn degrees (the lead's dial, 14 November 2026: 165, the
// point still toward the crest, the body nearly level); the streaks'
// light (their red channel) is laid over the turf toward
// slope_streak_pale at slope_streak_mix (0.2 gave the sense without
// being seen; 0, the lead's choice of 14 November 2026 at night: the
// turf alone, and the streaks are not even read); the turf repeats
// every slope_turf_px of canvas.
uniform float slope_break_turn = 165.0;
uniform float slope_streak_mix = 0.0;
uniform vec3 slope_streak_pale = vec3(0.92, 0.94, 0.59);
uniform float slope_turf_px = 768.0;
// The rim (off by default; the lead prefers the crests without it,
// 14 November 2026; the developer overlay's key R turns it on): at a
// crest, the face toward the viewer hides the first row of the face
// behind it. A point just behind the line (its ground rising toward the
// screen's bottom, the ground SLOPE_RIM_TILES nearer the viewer rising
// the other way, the two folded) is drawn as that nearer face, shaded by
// SLOPE_RIM_SHADE: the only cue of up and down that needs no light.
uniform bool slope_rim = false;
const float SLOPE_RIM_TILES = 0.9;
const float SLOPE_RIM_SHADE = 0.82;
// A tile's half width and half height on the canvas.
const vec2 TILE_HALF_PX = vec2(32.0, 16.0);
// The slope shows whole from SLOPE_SHOWN_AT metres a tile and not at all
// below (one image a pixel, no fade into the meadow: two grasses over
// each other blurred, 13 November 2026); the rim's near face counts from
// SLOPE_SHOW_FROM.
const float SLOPE_SHOW_FROM = 0.04;
const float SLOPE_SHOW_FULL = 0.14;
const float SLOPE_SHOWN_AT = 0.5 * (SLOPE_SHOW_FROM + SLOPE_SHOW_FULL);
// Against repetition: the canvas is cut into cells of OFFSET_CELL_PX, each
// reading the images at its own random offset, and a point blends its
// four nearest cells' readings (bilinearly), so no seam shows. For the
// meadow between the slopes.
const float OFFSET_CELL_PX = 150.0;
// How far the noise moves a cell's edge (in cells) and how sharp the
// choice of one copy is; both réglé, set by the project lead's eye.
const float OFFSET_RAG = 0.7;
const float OFFSET_SHARP = 16.0;

uniform sampler2D noise_texture : repeat_enable, filter_linear;
// Noise period, in texture units (one unit is one texture, four metres).
uniform float noise_scale = 0.09;
// Period of the zones where one shifted variant is laid: wide and few,
// so the ground stays calm; the cuts between them are short.
uniform float variant_scale = 0.05;
// Where the shifted copies are taken from, in texture units.
uniform vec2 second_offset = vec2(0.37, 0.63);
// Whether the textures are laid in shifted variants (the woods) or as
// they are (the meadow, whose sister already breaks the repetition).
uniform bool has_variants = false;
// A sister image of the ground (same grass, drawn differently), blended
// with the first over slow noise.
uniform sampler2D sibling_texture : repeat_enable, filter_linear_mipmap;
uniform bool has_sibling = false;
// Share of the ground the sibling covers, and a tint to bring its tone
// to the first image's when the two differ (white: none).
uniform float sibling_cover = 0.5;
uniform vec3 sibling_tint : source_color = vec3(1.0);
// Share of the base's bare spots (its brown pixels) kept; the others
// show the sibling's grass instead. Needs a sibling.
uniform float bare_keep = 1.0;
// Up to two more compatible textures of the same terrain (made with the
// first as style reference), each shown in soft patches of its own:
// "second" over wide areas, "worn" in a few spots.
uniform sampler2D second_texture : repeat_enable, filter_linear_mipmap;
uniform bool has_second = false;
uniform float second_scale = 0.03;
uniform float second_cover = 0.35;
// Width of the fade at a patch's edge (0.1 is a crisp spot; 0.3 or more
// melts one water into another).
uniform float second_softness = 0.1;
uniform sampler2D worn_texture : repeat_enable, filter_linear_mipmap;
uniform bool has_worn = false;
// Period of the patches, in texture units, and how much ground they take.
uniform float worn_scale = 0.05;
uniform float worn_cover = 0.15;
uniform float worn_softness = 0.1;
// Tone variation without another image: the same texture, tinted a
// little (drier, lighter) over wide slow zones. Same tufts by
// construction; strength and pace are numbers.
uniform vec3 dry_tint : source_color = vec3(1.07, 1.03, 0.86);
uniform float dry_scale = 0.018;
uniform float dry_cover = 0.5;
uniform float dry_strength = 0.6;
uniform float dry_softness = 0.3;
// The terrain's own tone over everything: white for the meadow, darker
// and cooler for the shade of the woods.
uniform vec3 base_tint : source_color = vec3(1.0);
// Where a terrain spills over its neighbour, the vertex alpha fades
// across the border; a noise read at this period erodes that fade so the
// edge is ragged, not straight.
uniform float edge_scale = 1.5;
// Water lightens near its banks: when shore_lighten is above zero, the
// vertex colour's green channel carries 1 - nearness of the bank, and the
// ground is tinted by shore_tint by that much, ragged by the same noise.
uniform float shore_lighten = 0.0;
uniform vec3 shore_tint : source_color = vec3(1.35, 1.3, 1.1);
// A thin darker line at the very edge of the water (the wet bank).
uniform float bank_line = 0.0;
// The bank itself: where the water spills over the land (vertex alpha
// below 1), the shader lays the bank strip instead of water: x across
// the bank (0 at the water), y along the river; its outer edge eroded
// like any spill.
uniform sampler2D bank_texture : repeat_enable, filter_linear_mipmap;
uniform bool has_bank = false;
// A second strip of another matter (earth beside sand), chosen over
// slow stretches along the river so the bank changes.
uniform sampler2D bank2_texture : repeat_enable, filter_linear_mipmap;
uniform bool has_bank2 = false;
// A third matter (pebbles), not drawn for now.
uniform sampler2D bank3_texture : repeat_enable, filter_linear_mipmap;
uniform bool has_bank3 = false;
// The bank's width across the spill varies along the river between
// bank_reach_min and bank_reach (1 = the whole spill); beyond it the land
// shows. bank_vary is the period of that variation along the river.
uniform float bank_reach = 1.0;
uniform float bank_reach_min = 0.4;
// Width of the water's spill over the land, in tiles (the fringe's
// alpha fades over it), so distances across the bank are in tiles.
uniform float bank_spill = 1.0;
// Below this wander the bank vanishes and the grass meets the water;
// bank_gate_width is how softly it comes back.
uniform float bank_gate = 0.3;
uniform float bank_gate_width = 0.2;
uniform float bank_vary = 0.3;
// How far the bank bites into the water at most, in tiles, and the
// scale of the fine grain that roughens its two edges.
uniform float bank_into = 0.6;
uniform float bank_edge = 9.0;
// A terrain whose spill exists only for its bank (water) spills nothing
// when it has no bank texture.
uniform bool spill_only_with_bank = false;
// The current: soft lighter streaks stretched along the river's axis
// (the texture's y), drifting with time. Drawn by the shader, so they
// never repeat as a tile would and they move. Zero turns them off.
uniform float current_strength = 0.0;
uniform float current_scale = 3.0;
uniform float current_stretch = 6.0;
uniform float current_speed = 0.04;
uniform float current_cover = 0.3;
// Development: the time the streaks have run for, pinned so that two
// captures can be compared pixel by pixel (SOUL_INVASION_WATER_TIME);
// negative, the clock's own.
uniform float flow_time = -1.0;

// Soft patches covering about `cover` of the ground, from the noise read
// at `scale` with an offset so each layer has its own shape.
float patches(vec2 uv, float scale, vec2 shift, float cover, float softness) {
	float m = texture(noise_texture, uv * scale + shift).r;
	float threshold = 1.0 - cover;
	return smoothstep(threshold - softness, threshold + softness, m);
}

// A texture laid in four variants shifted (never turned), chosen by three
// soft noises, so the four-metre grid is out of phase from one zone to
// the next.
vec2 uv_b(vec2 uv) { return uv + second_offset; }
vec2 uv_c(vec2 uv) { return uv + vec2(0.11, 0.47); }
vec2 uv_d(vec2 uv) { return uv + vec2(0.73, 0.29); }
vec3 variant_weights(vec2 uv) {
	if (!has_variants) {
		return vec3(0.0);
	}
	float n1 = texture(noise_texture, uv * variant_scale).r;
	float n2 = texture(noise_texture, uv * variant_scale * 0.7 + vec2(0.41, 0.17)).r;
	float n3 = texture(noise_texture, uv * variant_scale * 1.3 + vec2(0.89, 0.61)).r;
	return vec3(smoothstep(0.47, 0.53, n1), smoothstep(0.47, 0.53, n2), smoothstep(0.47, 0.53, n3));
}
// A texture's four variants blended by the weights, reading only the
// variants whose weight is not zero
// (the weights' transition is narrow: nearly everywhere one variant alone
// counts) and with the weights worked out once for all the layers. Read
// with the derivatives of `uv` (dx, dy), so the mipmap level is the one
// the hardware picks for the full blend, inside the branches too.
vec4 varied_once(sampler2D tex, vec2 uv, vec3 w, vec2 dx, vec2 dy) {
	vec4 left = vec4(0.0);
	vec4 right = vec4(0.0);
	if (w.y < 1.0) {
		if (w.x <= 0.0) {
			left = textureGrad(tex, uv, dx, dy);
		} else if (w.x >= 1.0) {
			left = textureGrad(tex, uv_b(uv), dx, dy);
		} else {
			left = mix(textureGrad(tex, uv, dx, dy), textureGrad(tex, uv_b(uv), dx, dy), w.x);
		}
	}
	if (w.y > 0.0) {
		if (w.z <= 0.0) {
			right = textureGrad(tex, uv_c(uv), dx, dy);
		} else if (w.z >= 1.0) {
			right = textureGrad(tex, uv_d(uv), dx, dy);
		} else {
			right = mix(textureGrad(tex, uv_c(uv), dx, dy), textureGrad(tex, uv_d(uv), dx, dy), w.z);
		}
	}
	if (w.y <= 0.0) {
		return left;
	}
	if (w.y >= 1.0) {
		return right;
	}
	return mix(left, right, w.y);
}
// The same for the canvas's own texture (TEXTURE): a function may take
// built-in textures or uniform ones, never both.
vec4 varied_once_builtin(sampler2D tex, vec2 uv, vec3 w, vec2 dx, vec2 dy) {
	vec4 left = vec4(0.0);
	vec4 right = vec4(0.0);
	if (w.y < 1.0) {
		if (w.x <= 0.0) {
			left = textureGrad(tex, uv, dx, dy);
		} else if (w.x >= 1.0) {
			left = textureGrad(tex, uv_b(uv), dx, dy);
		} else {
			left = mix(textureGrad(tex, uv, dx, dy), textureGrad(tex, uv_b(uv), dx, dy), w.x);
		}
	}
	if (w.y > 0.0) {
		if (w.z <= 0.0) {
			right = textureGrad(tex, uv_c(uv), dx, dy);
		} else if (w.z >= 1.0) {
			right = textureGrad(tex, uv_d(uv), dx, dy);
		} else {
			right = mix(textureGrad(tex, uv_c(uv), dx, dy), textureGrad(tex, uv_d(uv), dx, dy), w.z);
		}
	}
	if (w.y <= 0.0) {
		return left;
	}
	if (w.y >= 1.0) {
		return right;
	}
	return mix(left, right, w.y);
}

// Two grounds meet without a ghost: rather than fading one drawing over
// the other (two half-transparent drawings read as doubled tufts), the
// one whose drawing is darker there (a tuft, its ink) wins, within a
// narrow band around where the mask changes. `w` is the soft mask.
uniform float meet_band = 0.12;
uniform float meet_depth = 0.3;
// Where the mask changes, the two grounds interlock in pieces about a
// tile across (each piece whole), instead of fading over each other.
uniform float meet_grain = 0.9;
// The shade a spilling ground lays over its neighbour, and how dark.
uniform vec3 fringe_colour : source_color = vec3(0.237, 0.402, 0.181);
uniform float fringe_strength = 0.55;
vec4 meet(vec4 a, vec4 b, float w, float meet_noise) {
	float da = 1.0 - dot(a.rgb, vec3(0.333));
	float db = 1.0 - dot(b.rgb, vec3(0.333));
	float t = (w - 0.5) * 2.0 + (db - da) * meet_depth + meet_noise;
	return mix(a, b, smoothstep(-meet_band, meet_band, t));
}
// Whether `meet(a, b, w, meet_noise)` can show anything of b, whatever b
// is (its darkness is at most 1): when it cannot, the result is a,
// exactly, and b need not be read.
bool meet_shows(vec4 a, float w, float meet_noise) {
	return (w - 0.5) * 2.0 + dot(a.rgb, vec3(0.333)) * meet_depth + meet_noise > -meet_band;
}

// A cell's random number, from 0 to 1, for the seed `s`.
float offset_hash(vec2 cell, float s) {
	return fract(sin(cell.x * 12.9898 + cell.y * 78.233 + s) * 43758.5453);
}

// The four cells nearest canvas point `canvas`: their weights (`w`) and
// their offsets (`ox`, `oy`, in repetitions of an image), in the order
// (0, 0), (1, 0), (0, 1), (1, 1).
void offset_cells(vec2 canvas, out vec4 w, out vec4 ox, out vec4 oy) {
	vec2 g = canvas / OFFSET_CELL_PX - 0.5;
	vec2 i = floor(g);
	vec2 f = g - i;
	w = vec4((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y);
	ox = vec4(offset_hash(i, 1.0), offset_hash(i + vec2(1.0, 0.0), 1.0),
		offset_hash(i + vec2(0.0, 1.0), 1.0), offset_hash(i + vec2(1.0, 1.0), 1.0));
	oy = vec4(offset_hash(i, 7.0), offset_hash(i + vec2(1.0, 0.0), 7.0),
		offset_hash(i + vec2(0.0, 1.0), 7.0), offset_hash(i + vec2(1.0, 1.0), 7.0));
}

// A cheap integer hash of 32 bits (Wellons' lowbias32: two multiplies,
// three shifts; every bit of the input moves every bit of the output,
// so neighbouring cells get unrelated values). ChunkView.slope_turf_hash
// mirrors it bit for bit, so the choice can be tested off the GPU.
uint slope_turf_hash(uint x) {
	x ^= x >> 16u;
	x *= 0x7feb352du;
	x ^= x >> 15u;
	x *= 0x846ca68bu;
	x ^= x >> 16u;
	return x;
}

// The turf tile laid at `cell`, a cell of the turf's repetition on the
// canvas (the turf's UV floored, after the `fx` mirror, so a mirrored
// slope still chooses once a cell): hash(x, y) mod slope_turf_variants.
// ChunkView.slope_turf_variant mirrors it.
int slope_turf_variant(ivec2 cell) {
	uint h = slope_turf_hash(uint(cell.x) ^ slope_turf_hash(uint(cell.y)));
	return int(h % uint(slope_turf_variants));
}

// The row of the array for `cell` of the turf's repetition (see
// slope_angle_first): the cell's middle, in canvas px (`flip` the
// mirror), back to a map point, its steepness read there, then the
// angle and the nearest row.
int slope_turf_row(vec2 cell, vec2 flip) {
	if (slope_turf_angles <= 1) {
		return 0;
	}
	vec2 middle = (cell + 0.5) * slope_turf_px * flip;
	vec2 at = 0.5 * vec2(middle.x / TILE_HALF_PX.x + middle.y / TILE_HALF_PX.y,
		middle.y / TILE_HALF_PX.y - middle.x / TILE_HALF_PX.x);
	float s = length(texture(slope_index, at / index_tiles).rg);
	float deg = min(slope_angle_first + slope_angle_per_metre * s, slope_angle_last);
	float step = (slope_angle_last - slope_angle_first) / float(slope_turf_angles - 1);
	return clamp(int(round((deg - slope_angle_first) / step)), 0, slope_turf_angles - 1);
}

// The marsh (D71, 26 December 2026): where the index marks a tile
// waterlogged, this canvas (the grass's: marsh_tiles is 0 on the others)
// lays one of the marsh's tiles instead of the meadow. marsh_set holds
// them, one layer a tile, any lying beside any other; each covers
// marsh_tile_m metres of the map either way, read top-down as the
// meadow; the layer is the hash of its square of the map
// (ChunkView.marsh_tile_at mirrors it), so it never changes.
uniform sampler2DArray marsh_set : repeat_enable, filter_linear_mipmap_anisotropic;
uniform int marsh_tiles = 0;
uniform float marsh_tile_m = 16.0;

// The marsh lies level (26 December 2026): as drawn, its islands and the
// water's streaks all run down to the right, and the ground read as a
// slope. The tiles are laid sheared, each column of the map marsh_shear
// lower than the one to its west, so those lines lie level and what
// stands (the moss's blades) stays upright. The squares of the map are
// taken in the sheared space, so the tiles join as before.
// marsh_shear is réglé: set by the project lead's eye in the game.
// The world lays the same tiles (sim::marsh, D71): the shear, the
// tile's side and the hash change there too, or not at all.
uniform float marsh_shear = 0.5;
vec2 marsh_sheared(vec2 v) {
	return vec2(v.x, v.y + marsh_shear * v.x);
}
vec3 marsh_at(vec2 p, vec2 dx, vec2 dy) {
	vec2 marsh_uv = marsh_sheared(p) / marsh_tile_m;
	ivec2 cell = ivec2(floor(marsh_uv));
	uint h = slope_turf_hash(uint(cell.x) ^ slope_turf_hash(uint(cell.y)));
	return textureGrad(marsh_set, vec3(marsh_uv, float(h % uint(marsh_tiles))),
		marsh_sheared(dx) / marsh_tile_m, marsh_sheared(dy) / marsh_tile_m).rgb;
}

// The meadow lies level too (26 December 2026, the lead beside the marsh:
// the grass's rows of tufts ran down to the right and read as a slope).
// Every image of the land is laid with the marsh's shear, so what is
// level in the drawing is level on the screen (D44: level reads flat, a
// diagonal reads slope).
vec2 laid_level(vec2 v) {
	return vec2(v.x, v.y + marsh_shear * v.x);
}

// The slopes' one rule (the lead, 14 November 2026 in the evening:
// "the best picture we have ever had"). Where the ground at map point
// `p` (tiles) slopes, `lit` is the slope's colour at canvas point
// `canvas` (derivatives `dx`, `dy`), the slope covers the pixel whole
// and the meadow need not be read: true. Flat ground: false, `lit`
// untouched.
// Per pixel: `up` the uphill direction on the screen (y down), where
// the crest lies; `fx` +1 where the ground rises toward the screen's
// right, -1 toward its left (straight up or down the screen, a tie,
// settled once and for all so nothing flickers: -1 rising up, +1 rising
// down); `below` where the ground rises toward the viewer, the crest
// below. The streaks: as drawn or mirrored by `fx` where the crest is up
// the screen; where it lies below, turned by slope_break_turn and not
// mirrored, so the thin point still goes toward the crest (the break
// tells the crest, not the sense). The turf: ALWAYS as drawn or mirrored
// by `fx`, never turned, never upside down (REGLES-APPRISES H1). The
// streaks' light lies over the turf, pale, at slope_streak_mix; at 0
// the streaks are not read.
bool slope_lit(vec2 p, vec2 canvas, vec2 dx, vec2 dy, out vec3 lit) {
	vec2 rise = texture(slope_index, p / index_tiles).rg;
	float s = length(rise);
	bool rim = false;
	if (slope_rim && rise.x + rise.y > 0.0) {
		vec2 near = texture(slope_index, (p + vec2(0.7071) * SLOPE_RIM_TILES) / index_tiles).rg;
		if (near.x + near.y < 0.0 && dot(rise, near) < 0.0 && length(near) > SLOPE_SHOW_FROM) {
			rise = near;
			s = length(rise);
			rim = true;
		}
	}
	if (s < SLOPE_SHOWN_AT) {
		return false;
	}
	vec2 g = rise / s;
	vec2 up = vec2(TILE_HALF_PX.x * (g.x - g.y), TILE_HALF_PX.y * (g.x + g.y));
	float fx = up.x != 0.0 ? sign(up.x) : sign(up.y);
	bool below = up.y > 0.0;
	float light = 0.0;
	if (slope_streak_mix > 0.0) {
		mat2 lay = mat2(vec2(fx, 0.0), vec2(0.0, 1.0));
		if (below) {
			float turn = radians(slope_break_turn);
			lay = mat2(vec2(cos(turn), sin(turn)), vec2(-sin(turn), cos(turn)));
		}
		light = textureGrad(slope_streaks, lay * (canvas / SLOPE_STREAK_PX),
			lay * (dx / SLOPE_STREAK_PX), lay * (dy / SLOPE_STREAK_PX)).r;
	}
	vec2 flip = vec2(fx, 1.0);
	vec2 turf_uv = canvas / slope_turf_px * flip;
	// The tile of this cell: the row its steepness gives, the tile its hash.
	vec2 cell = floor(turf_uv);
	int angle = slope_turf_row(cell, flip);
	int layer = min(angle * slope_turf_variants + slope_turf_variant(ivec2(cell)),
		slope_turf_angles * slope_turf_variants - 1);
	vec3 turf = textureGrad(slope_turf_set, vec3(turf_uv, float(layer)),
		dx / slope_turf_px * flip, dy / slope_turf_px * flip).rgb * slope_tint;
	lit = mix(turf, slope_streak_pale, light * slope_streak_mix);
	if (rim) {
		lit *= SLOPE_RIM_SHADE;
	}
	return true;
}

void fragment() {
	vec2 uv = UV;
	// The clock the streaks run by (pinned by flow_time in development).
	float now = flow_time < 0.0 ? TIME : flow_time;
	// The derivatives the images are read with, before a pixel can be
	// discarded, a mipmap level sharper.
	vec2 duv_x = dFdx(uv) * SHARPEN;
	vec2 duv_y = dFdy(uv) * SHARPEN;
	// This terrain's tiles, from the ground index; the forest's spill
	// over its neighbours, its opacity spread from the tile's corners over
	// the diamond's two triangles, as a mesh's vertex colours were.
	vec2 at = uv * 4.0;
	vec2 cell = floor(at);
	vec2 in_cell = at - cell;
	vec4 index = texture(ground_index, (cell + 0.5) / index_tiles);
	int bits = int(round(index.r * 255.0));
	float spill = 1.0;
	if ((bits & index_bit) == 0) {
		if (index_bit != INDEX_FOREST || (bits & INDEX_FRINGE) == 0) {
			discard;
		}
		float v0 = index.g;
		float v1 = texture(ground_index, (cell + vec2(1.5, 0.5)) / index_tiles).g;
		float v2 = texture(ground_index, (cell + vec2(1.5, 1.5)) / index_tiles).g;
		float v3 = texture(ground_index, (cell + vec2(0.5, 1.5)) / index_tiles).g;
		spill = in_cell.x >= in_cell.y
			? v0 + in_cell.x * (v1 - v0) + in_cell.y * (v2 - v1)
			: v0 + in_cell.x * (v2 - v3) + in_cell.y * (v3 - v0);
	}
// The land: its layers, read only where they can show (meet_shows),
// then the terrain's own edge and bank.
vec4 tint = vec4(1.0, 1.0, 1.0, spill);
float alpha = tint.a;
if (alpha < 1.0 && spill_only_with_bank && !has_bank) {
	alpha = 0.0;
}
// The forest's edge over the grass: its own floor, whole or not at all
// along a ragged line (two drawings showing through each other read as
// ghosts), and beyond it a shade fading out, so the line between them
// follows neither the tiles nor a straight edge. Worked out first: where
// the floor does not reach, only the shade shows and no layer is read.
bool edged = !has_bank && alpha < 1.0;
float floor_in = 1.0;
float edge_shade = 0.0;
if (edged) {
	float e = texture(noise_texture, uv * edge_scale + vec2(0.23, 0.71)).r;
	float e2 = texture(noise_texture, uv * edge_scale * 3.7 + vec2(0.61, 0.08)).r;
	float rag = e * 0.65 + e2 * 0.35;
	floor_in = smoothstep(rag - 0.02, rag + 0.02, alpha * 1.15 - 0.15);
	edge_shade = smoothstep(0.0, 1.0, alpha) * fringe_strength;
}
if (edged && floor_in <= 0.0) {
	COLOR = vec4(fringe_colour * tint.rgb, max(floor_in, edge_shade));
} else {
// The slopes: the canvas point and its derivatives, and the slope
// first; where it covers the pixel whole, nothing of the meadow shows
// and none of its layers is read.
vec2 canvas = vec2(at.x - at.y, at.x + at.y) * TILE_HALF_PX;
vec2 canvas_dx = vec2(duv_x.x - duv_x.y, duv_x.x + duv_x.y) * 4.0 * TILE_HALF_PX;
vec2 canvas_dy = vec2(duv_y.x - duv_y.y, duv_y.x + duv_y.y) * 4.0 * TILE_HALF_PX;
vec3 slope = vec3(0.0);
bool sloped = slopes_drawn > 0 && slope_lit(at, canvas, canvas_dx, canvas_dy, slope);
if (!sloped && marsh_tiles > 0 && (bits & INDEX_WATERLOGGED) != 0) {
	// The marsh's tile covers the pixel whole, as a slope does: nothing
	// of the meadow shows and none of its layers is read.
	slope = marsh_at(at, duv_x * 4.0, duv_y * 4.0);
	sloped = true;
}
float grain = 0.0;
// The variants' weights, once for every layer, and the derivatives the
// layers are read with (varied_once).
vec3 vw = vec3(0.0);
vec4 ground = vec4(0.0, 0.0, 0.0, 1.0);
// The land's images are read laid level (laid_level).
vec2 luv = laid_level(uv);
vec2 lduv_x = laid_level(duv_x);
vec2 lduv_y = laid_level(duv_y);
if (!sloped) {
	grain = (texture(noise_texture, uv * 0.8 + vec2(0.37, 0.19)).r - 0.5) * 2.0 * meet_grain;
	vw = variant_weights(uv);
}
if (sloped) {
	// Nothing of the meadow shows.
} else if (slopes_drawn > 0) {
	// The meadow at random offsets against repetition (offset_cells).
	vec4 cell_w;
	vec4 cell_ox;
	vec4 cell_oy;
	// The cells' edges ragged by the noise, and one copy at a time: the
	// weights sharpened, so two copies show through each other only on a
	// thin line (26 December 2026, the lead zooming in: "on voit des
	// couches d'herbe qui se superposent"; blended across the whole cell,
	// up to four copies showed through each other nearly everywhere).
	vec2 cells_at = canvas + (vec2(texture(noise_texture, uv * 0.9 + vec2(0.13, 0.57)).r,
		texture(noise_texture, uv * 0.9 + vec2(0.71, 0.29)).r) - 0.5) * OFFSET_RAG * OFFSET_CELL_PX;
	offset_cells(cells_at, cell_w, cell_ox, cell_oy);
	cell_w = pow(cell_w, vec4(OFFSET_SHARP));
	cell_w /= cell_w.x + cell_w.y + cell_w.z + cell_w.w;
	ground = cell_w.x * varied_once_builtin(TEXTURE, luv + vec2(cell_ox.x, cell_oy.x), vw, lduv_x, lduv_y)
		+ cell_w.y * varied_once_builtin(TEXTURE, luv + vec2(cell_ox.y, cell_oy.y), vw, lduv_x, lduv_y)
		+ cell_w.z * varied_once_builtin(TEXTURE, luv + vec2(cell_ox.z, cell_oy.z), vw, lduv_x, lduv_y)
		+ cell_w.w * varied_once_builtin(TEXTURE, luv + vec2(cell_ox.w, cell_oy.w), vw, lduv_x, lduv_y);
} else {
	ground = varied_once_builtin(TEXTURE, luv, vw, lduv_x, lduv_y);
}
// Each layer is read only where it can show (meet_shows): the same
// picture, fewer reads.
if (has_sibling && !sloped) {
	float n = texture(noise_texture, uv * noise_scale).r;
	float threshold = 1.0 - sibling_cover;
	float weight = smoothstep(threshold - 0.15, threshold + 0.15, n);
	// The base's bare spots (its brown pixels) not kept take the
	// sibling's grass: read only on a bare pixel.
	float bare_taken = 0.0;
	if (bare_keep < 1.0) {
		float bare = smoothstep(0.0, 0.08, ground.r - ground.g);
		if (bare > 0.0) {
			float kept = patches(uv, 0.06, vec2(0.9, 0.4), bare_keep, 0.1);
			bare_taken = bare * (1.0 - kept);
		}
	}
	if (bare_taken > 0.0 || meet_shows(ground, weight, grain)) {
		vec4 sibling = varied_once(sibling_texture, luv, vw, lduv_x, lduv_y);
		sibling.rgb *= sibling_tint;
		ground = mix(meet(ground, sibling, weight, grain), sibling, bare_taken);
	}
}
// Dry zones: a soft, wide mask; the tint is applied at most at
// dry_strength so the change stays a half-tone.
if (!sloped) {
	float d = texture(noise_texture, uv * dry_scale + vec2(0.8, 0.1)).r;
	float dry_threshold = 1.0 - dry_cover;
	float dry = smoothstep(dry_threshold - dry_softness, dry_threshold + dry_softness, d) * dry_strength;
	ground.rgb = mix(ground.rgb, ground.rgb * dry_tint, dry);
}
if (has_second && !sloped) {
	float w2 = patches(uv, second_scale, vec2(0.2, 0.7), second_cover, second_softness);
	if (meet_shows(ground, w2, grain)) {
		ground = meet(ground, varied_once(second_texture, luv, vw, lduv_x, lduv_y), w2, grain);
	}
}
if (has_worn && !sloped) {
	float w3 = patches(uv, worn_scale, vec2(0.5, 0.25), worn_cover, worn_softness);
	if (meet_shows(ground, w3, grain)) {
		ground = meet(ground, varied_once(worn_texture, luv, vw, lduv_x, lduv_y), w3, grain);
	}
}
// COLOR comes in already multiplied by the texture: rebuild it from
// the blended texture and the vertex colour, do not multiply again
// (that squares the colour and darkens it by half).
ground.rgb *= base_tint;
vec3 vertex_tint = tint.rgb;
if (current_strength > 0.0 && !sloped) {
	// Two drifts of streaks at different paces, read from the noise
	// squeezed across the river and stretched along it.
	vec2 flow = vec2(uv.x * current_scale, (uv.y - now * current_speed) * current_scale / current_stretch);
	vec2 flow2 = vec2(uv.x * current_scale * 1.7 + 0.5, (uv.y - now * current_speed * 0.6) * current_scale / current_stretch + 0.3);
	float s1 = texture(noise_texture, flow).r;
	float s2 = texture(noise_texture, flow2).r;
	float t = 1.0 - current_cover;
	float streak = max(smoothstep(t - 0.08, t + 0.08, s1), smoothstep(t, t + 0.12, s2) * 0.6);
	ground.rgb = mix(ground.rgb, ground.rgb * shore_tint, streak * current_strength);
}
if (shore_lighten > 0.0 && !sloped) {
	float raw = 1.0 - tint.g;
	float near = raw * shore_lighten;
	float e = texture(noise_texture, uv * edge_scale + vec2(0.61, 0.13)).r;
	near = smoothstep(e - 0.35, e + 0.35, near);
	ground.rgb = mix(ground.rgb, ground.rgb * shore_tint, near);
	if (bank_line > 0.0) {
		float line = smoothstep(0.86, 0.97, raw) * (1.0 - smoothstep(0.985, 1.0, raw));
		ground.rgb *= 1.0 - line * bank_line;
	}
}
if (has_bank) {
	// Signed distance from the water line in tiles: positive on the
	// land (the spill's alpha fades over one tile), negative in the
	// water (the shore channel fades over SHORE_WIDTH tiles).
	float s = tint.a < 1.0 ? (1.0 - tint.a) * bank_spill : -(tint.g * 3.0);
	// The bank's extent wanders slowly along the river: how far onto
	// the land, how far into the water.
	// Two wanders of unrelated periods added, so the bank never falls
	// back on one rhythm; the second is read at an odd scale.
	float along = uv.y * bank_vary;
	float w1 = texture(noise_texture, vec2(0.13, along + 0.41)).r;
	float w2 = texture(noise_texture, vec2(0.83, along * 2.7 + 0.11)).r;
	float wander = clamp(w1 * 0.7 + w2 * 0.5 - 0.1, 0.0, 1.0);
	float gate = smoothstep(bank_gate - bank_gate_width, bank_gate + bank_gate_width, wander);
	float reach = mix(bank_reach_min, bank_reach, wander) * gate;
	float i1 = texture(noise_texture, vec2(0.57, along * 0.8 + 0.23)).r;
	float i2 = texture(noise_texture, vec2(0.31, along * 3.1 + 0.67)).r;
	float into = clamp(i1 * 0.8 + i2 * 0.5 - 0.15, 0.0, 1.0) * bank_into * gate;
	float x = clamp((s + into) / max(reach + into, 0.05), 0.0, 1.0);
	vec3 strip = textureGrad(bank_texture, vec2(x, uv.y), vec2(0.0), vec2(0.0)).rgb;
	if (has_bank2) {
		float pick = texture(noise_texture, vec2(0.71, along * 0.6 + 0.07)).r;
		strip = mix(strip, textureGrad(bank2_texture, vec2(x, uv.y), vec2(0.0), vec2(0.0)).rgb, smoothstep(0.45, 0.55, pick));
	}
	// Both edges fade over a short distance, ragged by a fine grain
	// only, so the bank stays continuous.
	float e1 = texture(noise_texture, uv * bank_edge).r;
	float e2 = texture(noise_texture, uv * bank_edge * 1.3 + vec2(0.5, 0.2)).r;
	float f_out = smoothstep(e1 - 0.35, e1 + 0.35, clamp((reach - s) / 0.3, 0.0, 1.0));
	float f_in = smoothstep(e2 - 0.35, e2 + 0.35, clamp((s + into) / 0.2, 0.0, 1.0));
	float cover = f_out * f_in;
	if (tint.a < 1.0) {
		ground.rgb = strip;
		alpha = cover;
	} else {
		ground.rgb = mix(ground.rgb, strip, cover);
	}
} else if (edged) {
	ground.rgb = mix(fringe_colour, ground.rgb, floor_in);
	alpha = max(floor_in, edge_shade);
}
COLOR = vec4(sloped ? slope : ground.rgb * vertex_tint, alpha);
}
}
