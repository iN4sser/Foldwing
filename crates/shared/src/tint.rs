//! Dark colors for emails that bring their own light ones. The interface reads the colors an email has on
//! white paper, and asks here what each of them becomes on a dark page.

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgb(pub f32, pub f32, pub f32);
pub const WHITE: Rgb = Rgb(1., 1., 1.);

/// What lies behind a piece of an email: as the sender made it, and as it is shown now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ground {
    pub old: Rgb,
    pub new: Rgb,
    flipped: bool,
}
impl Ground {
    /// The white paper of the email, and the dark one it gets instead.
    pub fn new(paper: Rgb) -> Self {
        Ground { old: WHITE, new: paper, flipped: true }
    }
    /// The ground inside an element with this background.
    pub fn under(self, back: Rgb, alpha: f32, paper: Rgb) -> Self {
        let m = |a: f32, b: f32| a * alpha + b * (1. - alpha);
        let old = Rgb(m(back.0, self.old.0), m(back.1, self.old.1), m(back.2, self.old.2));
        if close(old, self.old) {
            return self;
        }
        match darker(old, paper, 0.) {
            Some(new) => Ground { old, new, flipped: true },
            None => Ground { old, new: old, flipped: false },
        }
    }
    pub fn text(self, c: Rgb) -> Rgb {
        // Senders hide the lines for the preview this way, and they stay hidden.
        if contrast(c, self.old) < 1.3 {
            return self.new;
        }
        let (h, s, mut l) = hsl(c);
        if self.flipped {
            l = 0.93 - 0.5 * l;
        }
        let step = if light(self.new) < 0.18 { 0.03 } else { -0.03 };
        while contrast(rgb(h, s, l), self.new) < 4.5 && (0. ..=1.).contains(&(l + step)) {
            l += step;
        }
        rgb(h, s, l)
    }
    pub fn line(self, c: Rgb, paper: Rgb) -> Rgb {
        let (h, s, l) = hsl(c);
        match darker(c, paper, 0.08) {
            _ if !self.flipped => c,
            Some(c) => c,
            None if l < 0.3 => rgb(h, s, 0.45),
            None => c,
        }
    }
}
/// A light color in its dark form. Strong and dark colors, such as those of buttons, have none and stay.
fn darker(c: Rgb, paper: Rgb, lift: f32) -> Option<Rgb> {
    let (h, s, l) = hsl(c);
    if l < 0.65 {
        return None;
    }
    let (ph, ps, pl) = hsl(paper);
    let gray = s < 0.12 || l > 0.985;
    Some(if gray { rgb(ph, ps * 0.9, pl + lift + (1. - l) * 0.7) } else { rgb(h, s * 0.5, pl + lift + (1. - l) * 0.7) })
        .map(|n| if l > 0.995 && lift == 0. { paper } else { n })
}
fn close(a: Rgb, b: Rgb) -> bool {
    (a.0 - b.0).abs().max((a.1 - b.1).abs()).max((a.2 - b.2).abs()) < 0.004
}
fn light(c: Rgb) -> f32 {
    let f = |v: f32| {
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
}
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
fn hsl(Rgb(r, g, b): Rgb) -> (f32, f32, f32) {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) / 2., max - min);
    if d < 1e-5 {
        return (0., 0., l);
    }
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.)
    } else if max == g {
        (b - r) / d + 2.
    } else {
        (r - g) / d + 4.
    };
    (h, d / (1. - (2. * l - 1.).abs()), l)
}
fn rgb(h: f32, s: f32, l: f32) -> Rgb {
    let l = l.clamp(0., 1.);
    let f = |n: f32| {
        let k = (n + h * 2.).rem_euclid(12.);
        l - s * l.min(1. - l) * (k - 3.).min(9. - k).clamp(-1., 1.)
    };
    Rgb(f(0.), f(8.), f(4.))
}
impl Rgb {
    /// Reads what a browser says about a finished style: "rgb(1, 2, 3)", "rgba(1, 2, 3, 0.5)" or "#17233a".
    pub fn read(s: &str) -> Option<(Rgb, f32)> {
        let s = s.trim();
        if let Some(h) = s.strip_prefix('#') {
            let n = u32::from_str_radix(h, 16).ok().filter(|_| h.len() == 6)?;
            return Some((Rgb((n >> 16) as f32 / 255., (n >> 8 & 255) as f32 / 255., (n & 255) as f32 / 255.), 1.));
        }
        let v: Vec<f32> = s
            .strip_prefix("rgb")?
            .trim_start_matches('a')
            .trim_matches(['(', ')'])
            .split([',', ' ', '/'])
            .filter(|p| !p.is_empty())
            .map(|p| p.parse().ok())
            .collect::<Option<_>>()?;
        (v.len() >= 3).then(|| (Rgb(v[0] / 255., v[1] / 255., v[2] / 255.), v.get(3).copied().unwrap_or(1.)))
    }
    pub fn css(self) -> String {
        let n = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
        format!("#{:02x}{:02x}{:02x}", n(self.0), n(self.1), n(self.2))
    }
}
#[test]
fn light_emails_turn_dark() {
    let c = |s: &str| Rgb::read(s).unwrap().0;
    let paper = c("#17233a");
    let page = Ground::new(paper);
    assert_eq!(page.under(WHITE, 1., paper), page);
    // Whatever the sender chose, the text can be read, also on its own kinds of ground.
    for back in ["#ffffff", "#f5f5f5", "#dddddd", "#fff3cd", "#e8f0fe", "#ffd400", "#1a73e8", "#0a7d33", "#222222", "#000000", "#808080", "#ff8080"] {
        let g = page.under(c(back), 1., paper);
        for text in ["#000000", "#333333", "#666666", "#999999", "#1155cc", "#c00000", "#ffffff", "#ff6600", "#0000ee"] {
            if contrast(c(text), g.old) >= 1.3 {
                assert!(contrast(g.text(c(text)), g.new) >= 4.4, "{text} on {back}: {:?} on {:?}", g.text(c(text)).css(), g.new.css());
            }
        }
    }
    // Light grounds become dark, and the color of a button stays.
    assert!(light(page.under(c("#fff3cd"), 1., paper).new) < 0.08);
    assert_eq!(page.under(c("#1a73e8"), 1., paper).new, c("#1a73e8"));
    assert_eq!(page.under(c("#1a73e8"), 1., paper).text(WHITE).css(), "#ffffff");
    // A line hidden in white on white stays hidden.
    assert_eq!(page.text(c("#fefefe")), paper);
    assert!(contrast(page.line(c("#dddddd"), paper), paper) < 2.5);
    for s in ["#17233a", "#1a73e8", "#fff3cd", "#00ff7f"] {
        let (h, sat, l) = hsl(c(s));
        assert_eq!(rgb(h, sat, l).css(), s);
    }
    assert_eq!(Rgb::read("rgba(255, 0, 0, 0.5)"), Some((Rgb(1., 0., 0.), 0.5)));
    assert_eq!(Rgb::read("rgb(255 0 0 / 0.5)"), Some((Rgb(1., 0., 0.), 0.5)));
}
