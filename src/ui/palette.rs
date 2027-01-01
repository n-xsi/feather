use eframe::egui;

/// sRGB, 0..1
type Rgb = [f32; 3];

/// Most prominent first
pub type Palette = [Rgb; 4];

/// For songs without a cover
pub const DEFAULT_PALETTE: Palette = [[0.42; 3], [0.20; 3], [0.32; 3], [0.12; 3]];

/// Prefers colourful ones.
pub fn palette_of(img: &egui::ColorImage) -> Palette {
    let px: Vec<Rgb> = img
        .pixels()
        .iter()
        .filter(|c| c.a() > 128)
        .map(|c| [c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0])
        .collect();
    if px.is_empty() {
        return DEFAULT_PALETTE;
    }
    let mut groups = groups(&px);
    groups.retain(|(_, size)| *size > 0);
    let score = |(c, size): &(Rgb, usize)| (*size as f32 / px.len() as f32).sqrt() * (0.15 + 1.5 * saturation(c));
    groups.sort_by(|a, b| score(b).total_cmp(&score(a)));
    std::array::from_fn(|i| tame(groups[i % groups.len()].0))
}

/// k-means with six groups. Returns the average colour and size of each.
fn groups(px: &[Rgb]) -> Vec<(Rgb, usize)> {
    let distance = |a: &Rgb, b: &Rgb| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
    // start with the mean, then always the pixel farthest from the others
    let n = px.len() as f32;
    let mean = px.iter().fold([0.0; 3], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n, m[2] + p[2] / n]);
    let mut groups = vec![(mean, 0)];
    while groups.len() < 6 {
        let nearest = |p: &Rgb| groups.iter().map(|(c, _)| distance(p, c)).fold(f32::MAX, f32::min);
        let far = px.iter().max_by(|a, b| nearest(a).total_cmp(&nearest(b)));
        groups.push((*far.unwrap(), 0));
    }
    for _ in 0..10 {
        let mut sums = vec![([0.0f32; 3], 0usize); groups.len()];
        for p in px {
            let to = |i: usize| distance(p, &groups[i].0);
            let (sum, size) = &mut sums[(0..groups.len()).min_by(|&i, &j| to(i).total_cmp(&to(j))).unwrap()];
            *size += 1;
            for (s, v) in sum.iter_mut().zip(p) {
                *s += v;
            }
        }
        for ((mean, size), (sum, n)) in groups.iter_mut().zip(sums) {
            *size = n;
            if n > 0 {
                *mean = sum.map(|v| v / n as f32);
            }
        }
    }
    groups
}

fn saturation(c: &Rgb) -> f32 {
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    if hi <= 0.0 { 0.0 } else { (hi - lo) / hi }
}

/// For behind text. Dull colours get lighter, or it looks muddy. Bright ones get darker, or a white
/// cover washes out the lyrics.
fn tame(c: Rgb) -> Rgb {
    let grey = (c[0] + c[1] + c[2]) / 3.0;
    let boost = match saturation(&c) {
        s if s < 0.08 => 1.0,
        s if s < 0.6 => 1.45,
        _ => 1.1,
    };
    let c = c.map(|v| (grey + (v - grey) * boost).clamp(0.0, 1.0));
    let hi = c[0].max(c[1]).max(c[2]);
    let k = if hi > 0.6 { 0.6 / hi } else { 1.0 };
    c.map(|v| v * k)
}
