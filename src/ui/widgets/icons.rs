use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Stroke, StrokeKind, Ui};

/// The Lucide icons the handout uses, drawn as strokes so no image loader is
/// needed. Coordinates are Lucide's own 24-unit grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Search,
    ChevronDown,
    ChevronRight,
    ArrowLeft,
    ArrowRight,
    Refresh,
    ExternalLink,
    FolderOpen,
    Calculator,
    Globe,
    Terminal,
    Monitor,
    Lightbulb,
    Close,
    Check,
    Keyboard,
    LayoutGrid,
    RotateCcw,
    TriangleAlert,
    Ellipsis,
    CircleHelp,
    Settings,
    Sparkles,
    /// Fleet's own picture: a fanned deck of three amber cards.
    Deck,
    Clock,
    Pin,
    Info,
    Trash,
    Loader,
    Grip,
    Copy,
    ArrowRightLeft,
    Tag,
    Pencil,
    Moon,
    Sun,
    FileText,
    File,
    Eye,
    EyeOff,
    GridOff,
    PanelBottom,
    PanelBottomDashed,
    Mic,
    MicOff,
    Coffee,
    Cup,
    PinOff,
    Download,
    Circle,
    CircleDot,
    /// The mark GitHub draws beside a branch name.
    GitBranch,
    Flag,
    FlagOff,
    MapPin,
}

impl Icon {
    /// The icons a plugin can name for its tile, by their lucide names.
    pub const NAMED: [(&'static str, Icon); 31] = [
        ("layout-grid", Icon::LayoutGrid),
        ("copy", Icon::Copy),
        ("pin", Icon::Pin),
        ("tag", Icon::Tag),
        ("monitor", Icon::Monitor),
        ("keyboard", Icon::Keyboard),
        ("globe", Icon::Globe),
        ("terminal", Icon::Terminal),
        ("clock", Icon::Clock),
        ("sparkles", Icon::Sparkles),
        ("fleet", Icon::Deck),
        ("lightbulb", Icon::Lightbulb),
        ("calculator", Icon::Calculator),
        ("settings", Icon::Settings),
        ("moon", Icon::Moon),
        ("sun", Icon::Sun),
        ("file-text", Icon::FileText),
        ("file", Icon::File),
        ("eye", Icon::Eye),
        ("eye-off", Icon::EyeOff),
        ("grid-off", Icon::GridOff),
        ("panel-bottom", Icon::PanelBottom),
        ("panel-bottom-dashed", Icon::PanelBottomDashed),
        ("mic", Icon::Mic),
        ("mic-off", Icon::MicOff),
        ("coffee", Icon::Coffee),
        ("cup", Icon::Cup),
        ("pin-off", Icon::PinOff),
        ("download", Icon::Download),
        ("circle", Icon::Circle),
        ("circle-dot", Icon::CircleDot),
    ];

    /// The icon with this lucide name, in any case; None for a name WinCraft
    /// does not draw.
    pub fn named(name: &str) -> Option<Icon> {
        let name = name.trim();
        Self::NAMED
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|(_, icon)| *icon)
    }
}

struct Path {
    points: Vec<Pos2>,
}

impl Path {
    fn start(x: f32, y: f32) -> Self {
        Self {
            points: vec![pos2(x, y)],
        }
    }

    fn line(mut self, x: f32, y: f32) -> Self {
        self.points.push(pos2(x, y));
        self
    }

    /// Lucide rounds its corners with small arcs; a quadratic curve through the
    /// corner point is indistinguishable at 13 to 16 px.
    fn corner(mut self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        let from = *self.points.last().expect("a path always has a start");
        let control = pos2(cx, cy);
        let to = pos2(x, y);
        for step in 1..=6 {
            let t = step as f32 / 6.0;
            let a = from.lerp(control, t);
            let b = control.lerp(to, t);
            self.points.push(a.lerp(b, t));
        }
        self
    }

    fn arc(centre: Pos2, radius: f32, from_degrees: f32, to_degrees: f32) -> Self {
        let steps = 40;
        let points = (0..=steps)
            .map(|step| {
                let t = step as f32 / steps as f32;
                let angle = (from_degrees + (to_degrees - from_degrees) * t).to_radians();
                pos2(
                    centre.x + radius * angle.cos(),
                    centre.y + radius * angle.sin(),
                )
            })
            .collect();
        Self { points }
    }

    /// Continues with the points of another path, as when an arc closes a
    /// bulb's outline.
    fn then(mut self, other: Path) -> Self {
        self.points.extend(other.points);
        self
    }

    fn ellipse(centre: Pos2, radius_x: f32, radius_y: f32) -> Self {
        let mut path = Self::arc(centre, 1.0, 0.0, 360.0);
        for point in &mut path.points {
            *point = pos2(
                centre.x + (point.x - centre.x) * radius_x,
                centre.y + (point.y - centre.y) * radius_y,
            );
        }
        path
    }
    /// A rectangle with rounded corners, as Lucide's `rect` with `rx`.
    fn rounded(x: f32, y: f32, width: f32, height: f32, r: f32) -> Self {
        let (right, bottom) = (x + width, y + height);
        Self::start(x + r, y)
            .line(right - r, y)
            .corner(right, y, right, y + r)
            .line(right, bottom - r)
            .corner(right, bottom, right - r, bottom)
            .line(x + r, bottom)
            .corner(x, bottom, x, bottom - r)
            .line(x, y + r)
            .corner(x, y, x + r, y)
    }
}

/// The centres of the eye's upper and lower outline arcs.
const EYE_TOP: Pos2 = pos2(12.0, 15.744);
const EYE_BOTTOM: Pos2 = pos2(12.0, 8.256);

fn paths(icon: Icon) -> Vec<Path> {
    match icon {
        Icon::Search => vec![
            Path::arc(pos2(11.0, 11.0), 8.0, 0.0, 360.0),
            Path::start(21.0, 21.0).line(16.7, 16.7),
        ],
        Icon::ChevronDown => vec![Path::start(6.0, 9.0).line(12.0, 15.0).line(18.0, 9.0)],
        Icon::ChevronRight => vec![Path::start(9.0, 18.0).line(15.0, 12.0).line(9.0, 6.0)],
        Icon::ArrowLeft => vec![
            Path::start(12.0, 19.0).line(5.0, 12.0).line(12.0, 5.0),
            Path::start(19.0, 12.0).line(5.0, 12.0),
        ],
        Icon::ArrowRight => vec![
            Path::start(5.0, 12.0).line(19.0, 12.0),
            Path::start(12.0, 5.0).line(19.0, 12.0).line(12.0, 19.0),
        ],
        // The handout's refresh-cw: a 312° arc with an arrow head at the top right.
        Icon::Refresh => vec![
            Path::arc(pos2(12.0, 12.0), 9.0, 0.0, 312.0),
            Path::start(21.0, 3.0).line(21.0, 9.0).line(15.0, 9.0),
        ],
        Icon::ExternalLink => vec![
            Path::start(15.0, 3.0).line(21.0, 3.0).line(21.0, 9.0),
            Path::start(10.0, 14.0).line(21.0, 3.0),
            Path::start(18.0, 13.0)
                .line(18.0, 19.0)
                .corner(18.0, 21.0, 16.0, 21.0)
                .line(5.0, 21.0)
                .corner(3.0, 21.0, 3.0, 19.0)
                .line(3.0, 8.0)
                .corner(3.0, 6.0, 5.0, 6.0)
                .line(11.0, 6.0),
        ],
        Icon::FolderOpen => vec![Path::start(6.0, 14.0)
            .line(7.5, 11.1)
            .corner(8.07, 10.0, 9.24, 10.0)
            .line(20.0, 10.0)
            .corner(22.58, 10.0, 21.94, 12.5)
            .line(20.4, 18.5)
            .corner(20.0, 20.0, 18.45, 20.0)
            .line(4.0, 20.0)
            .corner(2.0, 20.0, 2.0, 18.0)
            .line(2.0, 5.0)
            .corner(2.0, 3.0, 4.0, 3.0)
            .line(7.9, 3.0)
            .corner(8.98, 3.0, 9.59, 3.9)
            .line(10.4, 5.1)
            .corner(11.01, 6.0, 12.07, 6.0)
            .line(18.0, 6.0)
            .corner(20.0, 6.0, 20.0, 8.0)
            .line(20.0, 10.0)],
        // Lucide's calculator, with its key dots drawn as short dashes: a
        // path of one point draws nothing.
        Icon::Calculator => {
            let mut paths = vec![
                Path::start(6.0, 2.0)
                    .line(18.0, 2.0)
                    .corner(20.0, 2.0, 20.0, 4.0)
                    .line(20.0, 20.0)
                    .corner(20.0, 22.0, 18.0, 22.0)
                    .line(6.0, 22.0)
                    .corner(4.0, 22.0, 4.0, 20.0)
                    .line(4.0, 4.0)
                    .corner(4.0, 2.0, 6.0, 2.0),
                Path::start(8.0, 6.0).line(16.0, 6.0),
            ];
            for y in [10.0, 14.0, 18.0] {
                for x in [8.0, 12.0, 16.0] {
                    paths.push(Path::start(x - 0.5, y).line(x + 0.5, y));
                }
            }
            paths
        }
        Icon::Terminal => vec![
            Path::start(4.0, 17.0).line(10.0, 11.0).line(4.0, 5.0),
            Path::start(12.0, 19.0).line(20.0, 19.0),
        ],
        Icon::Monitor => vec![
            Path::start(4.0, 4.0)
                .line(20.0, 4.0)
                .corner(22.0, 4.0, 22.0, 6.0)
                .line(22.0, 15.0)
                .corner(22.0, 17.0, 20.0, 17.0)
                .line(4.0, 17.0)
                .corner(2.0, 17.0, 2.0, 15.0)
                .line(2.0, 6.0)
                .corner(2.0, 4.0, 4.0, 4.0),
            Path::start(8.0, 21.0).line(16.0, 21.0),
            Path::start(12.0, 17.0).line(12.0, 21.0),
        ],
        // Lucide's lightbulb: the glass outline, then the two base strokes.
        Icon::Lightbulb => vec![
            Path::start(15.0, 14.0)
                .corner(15.4, 12.6, 16.5, 11.5)
                .corner(17.9, 10.2, 18.0, 8.0)
                .then(Path::arc(pos2(12.0, 8.0), 6.0, 0.0, -180.0))
                .corner(6.1, 10.2, 7.5, 11.5)
                .corner(8.6, 12.6, 9.0, 14.0),
            Path::start(9.0, 18.0).line(15.0, 18.0),
            Path::start(10.0, 22.0).line(14.0, 22.0),
        ],
        Icon::Keyboard => {
            let mut paths = vec![
                Path::start(4.0, 4.0)
                    .line(20.0, 4.0)
                    .corner(22.0, 4.0, 22.0, 6.0)
                    .line(22.0, 18.0)
                    .corner(22.0, 20.0, 20.0, 20.0)
                    .line(4.0, 20.0)
                    .corner(2.0, 20.0, 2.0, 18.0)
                    .line(2.0, 6.0)
                    .corner(2.0, 4.0, 4.0, 4.0),
                Path::start(7.0, 16.0).line(17.0, 16.0),
            ];
            for (x, y) in [
                (6.0, 8.0),
                (10.0, 8.0),
                (14.0, 8.0),
                (18.0, 8.0),
                (8.0, 12.0),
                (12.0, 12.0),
                (16.0, 12.0),
            ] {
                paths.push(Path::start(x - 0.5, y).line(x + 0.5, y));
            }
            paths
        }
        Icon::LayoutGrid => [(3.0, 3.0), (14.0, 3.0), (14.0, 14.0), (3.0, 14.0)]
            .into_iter()
            .map(|(x, y)| {
                Path::start(x + 1.0, y)
                    .line(x + 6.0, y)
                    .corner(x + 7.0, y, x + 7.0, y + 1.0)
                    .line(x + 7.0, y + 6.0)
                    .corner(x + 7.0, y + 7.0, x + 6.0, y + 7.0)
                    .line(x + 1.0, y + 7.0)
                    .corner(x, y + 7.0, x, y + 6.0)
                    .line(x, y + 1.0)
                    .corner(x, y, x + 1.0, y)
            })
            .collect(),
        // Lucide's rotate-ccw: most of a circle, the arrow head top left.
        Icon::RotateCcw => vec![
            Path::arc(pos2(12.0, 12.0), 9.0, 180.0, 500.0),
            Path::start(3.0, 3.0).line(3.0, 8.0).line(8.0, 8.0),
        ],
        Icon::TriangleAlert => vec![
            Path::start(10.3, 3.9)
                .line(1.8, 18.0)
                .corner(1.0, 20.0, 3.5, 21.0)
                .line(20.5, 21.0)
                .corner(23.0, 20.0, 22.2, 18.0)
                .line(13.7, 3.9)
                .corner(12.0, 1.5, 10.3, 3.9),
            Path::start(12.0, 9.0).line(12.0, 13.0),
            Path::start(11.5, 17.0).line(12.5, 17.0),
        ],
        Icon::Ellipsis => [5.0, 12.0, 19.0]
            .into_iter()
            .map(|x| Path::arc(pos2(x, 12.0), 1.0, 0.0, 360.0))
            .collect(),
        Icon::CircleHelp => vec![
            Path::arc(pos2(12.0, 12.0), 10.0, 0.0, 360.0),
            Path::start(9.1, 9.0)
                .corner(9.5, 6.5, 12.0, 6.5)
                .corner(15.0, 6.5, 15.0, 9.0)
                .corner(15.0, 11.0, 12.0, 12.0)
                .line(12.0, 13.5),
            Path::start(11.5, 17.0).line(12.5, 17.0),
        ],
        // Lucide's settings cog: eight teeth round a ring, a hole in the middle.
        Icon::Settings => {
            let centre = pos2(12.0, 12.0);
            let mut points = Vec::new();
            for tooth in 0..8 {
                let middle = tooth as f32 * 45.0;
                for (offset, radius) in [(-20.0, 7.6), (-10.0, 10.0), (10.0, 10.0), (20.0, 7.6)] {
                    let angle = (middle + offset).to_radians();
                    points.push(pos2(
                        centre.x + radius * angle.cos(),
                        centre.y + radius * angle.sin(),
                    ));
                }
            }
            points.push(points[0]);
            vec![Path { points }, Path::arc(centre, 3.0, 0.0, 360.0)]
        }
        // Lucide's sparkles: a four-pointed star with two small crosses.
        Icon::Deck => vec![
            Path::rounded(7.5, 1.5, 15.0, 10.5, 2.25),
            Path::rounded(4.5, 4.5, 16.5, 12.0, 2.25),
            Path::rounded(1.5, 9.0, 18.0, 13.5, 3.0),
        ],
        Icon::Sparkles => vec![
            Path::start(11.0, 2.5)
                .corner(12.5, 9.5, 19.5, 11.0)
                .corner(12.5, 12.5, 11.0, 19.5)
                .corner(9.5, 12.5, 2.5, 11.0)
                .corner(9.5, 9.5, 11.0, 2.5),
            Path::start(20.0, 3.0).line(20.0, 7.0),
            Path::start(18.0, 5.0).line(22.0, 5.0),
            Path::start(4.0, 17.0).line(4.0, 21.0),
            Path::start(2.0, 19.0).line(6.0, 19.0),
        ],
        Icon::Clock => vec![
            Path::arc(pos2(12.0, 12.0), 10.0, 0.0, 360.0),
            Path::start(12.0, 6.0).line(12.0, 12.0).line(16.0, 14.0),
        ],
        // Lucide's pin: the head, the collar and the point.
        Icon::Pin => vec![
            Path::start(5.0, 17.0)
                .line(19.0, 17.0)
                .line(19.0, 15.24)
                .corner(19.0, 14.0, 17.9, 13.45)
                .line(16.1, 12.55)
                .corner(15.0, 12.0, 15.0, 10.76)
                .line(15.0, 6.0)
                .line(16.0, 6.0)
                .corner(18.0, 6.0, 18.0, 4.0)
                .corner(18.0, 2.0, 16.0, 2.0)
                .line(8.0, 2.0)
                .corner(6.0, 2.0, 6.0, 4.0)
                .corner(6.0, 6.0, 8.0, 6.0)
                .line(9.0, 6.0)
                .line(9.0, 10.76)
                .corner(9.0, 12.0, 7.9, 12.55)
                .line(6.1, 13.45)
                .corner(5.0, 14.0, 5.0, 15.24)
                .line(5.0, 17.0),
            Path::start(12.0, 17.0).line(12.0, 22.0),
        ],
        Icon::Info => vec![
            Path::arc(pos2(12.0, 12.0), 10.0, 0.0, 360.0),
            Path::start(12.0, 16.0).line(12.0, 12.0),
            Path::start(11.5, 8.0).line(12.5, 8.0),
        ],
        // Lucide's trash-2: the lid, the bin and its two lines.
        Icon::Trash => vec![
            Path::start(3.0, 6.0).line(21.0, 6.0),
            Path::start(19.0, 6.0)
                .line(19.0, 20.0)
                .corner(19.0, 22.0, 17.0, 22.0)
                .line(7.0, 22.0)
                .corner(5.0, 22.0, 5.0, 20.0)
                .line(5.0, 6.0),
            Path::start(8.0, 6.0)
                .line(8.0, 4.0)
                .corner(8.0, 2.0, 10.0, 2.0)
                .line(14.0, 2.0)
                .corner(16.0, 2.0, 16.0, 4.0)
                .line(16.0, 6.0),
            Path::start(10.0, 11.0).line(10.0, 17.0),
            Path::start(14.0, 11.0).line(14.0, 17.0),
        ],
        // Lucide's loader-circle: most of a ring.
        Icon::Loader => vec![Path::arc(pos2(12.0, 12.0), 9.0, 0.0, 288.0)],
        Icon::Grip => [9.0, 15.0]
            .into_iter()
            .flat_map(|x| {
                [5.0, 12.0, 19.0]
                    .into_iter()
                    .map(move |y| Path::start(x - 0.5, y).line(x + 0.5, y))
            })
            .collect(),
        // Lucide's copy: the front sheet, and the corner of the one behind it.
        Icon::Copy => vec![
            Path::start(10.0, 8.0)
                .line(20.0, 8.0)
                .corner(22.0, 8.0, 22.0, 10.0)
                .line(22.0, 20.0)
                .corner(22.0, 22.0, 20.0, 22.0)
                .line(10.0, 22.0)
                .corner(8.0, 22.0, 8.0, 20.0)
                .line(8.0, 10.0)
                .corner(8.0, 8.0, 10.0, 8.0),
            Path::start(4.0, 16.0)
                .corner(2.0, 16.0, 2.0, 14.0)
                .line(2.0, 4.0)
                .corner(2.0, 2.0, 4.0, 2.0)
                .line(14.0, 2.0)
                .corner(16.0, 2.0, 16.0, 4.0),
        ],
        // Lucide's tag: the label with its cut corner pointing down right,
        // and the hole drawn as a short dash.
        Icon::Tag => vec![
            Path::start(12.586, 2.586)
                .corner(12.0, 2.0, 11.172, 2.0)
                .line(4.0, 2.0)
                .corner(2.0, 2.0, 2.0, 4.0)
                .line(2.0, 11.172)
                .corner(2.0, 12.0, 2.586, 12.586)
                .line(11.29, 21.29)
                .corner(13.0, 23.0, 14.71, 21.29)
                .line(21.29, 14.71)
                .corner(23.0, 13.0, 21.29, 11.29)
                .line(12.586, 2.586),
            Path::start(7.0, 7.5).line(8.0, 7.5),
        ],
        // Lucide's pencil: the rounded end top right, the point bottom left.
        Icon::Pencil => vec![
            Path::arc(pos2(19.18, 4.82), 2.82, 45.0, -135.0)
                .line(3.84, 16.17)
                .corner(3.5, 16.5, 3.34, 17.0)
                .line(2.02, 21.36)
                .corner(1.9, 22.1, 2.64, 21.98)
                .line(7.0, 20.66)
                .corner(7.5, 20.5, 7.83, 20.16)
                .line(21.17, 6.81),
            Path::start(15.0, 5.0).line(19.0, 9.0),
        ],
        Icon::Moon => vec![
            Path::arc(pos2(16.5, 7.5), 6.364, 225.0, 45.0).then(Path::arc(
                pos2(12.0, 12.0),
                9.0,
                0.0,
                270.0,
            )),
        ],
        Icon::Sun => {
            let mut paths = vec![Path::arc(pos2(12.0, 12.0), 4.0, 0.0, 360.0)];
            for (a, b, c, d) in [
                (12.0, 2.0, 12.0, 4.0),
                (12.0, 20.0, 12.0, 22.0),
                (4.93, 4.93, 6.34, 6.34),
                (17.66, 17.66, 19.07, 19.07),
                (2.0, 12.0, 4.0, 12.0),
                (20.0, 12.0, 22.0, 12.0),
                (6.34, 17.66, 4.93, 19.07),
                (19.07, 4.93, 17.66, 6.34),
            ] {
                paths.push(Path::start(a, b).line(c, d));
            }
            paths
        }
        Icon::FileText | Icon::File => {
            let mut paths = vec![
                Path::start(15.0, 2.0)
                    .line(6.0, 2.0)
                    .corner(4.0, 2.0, 4.0, 4.0)
                    .line(4.0, 20.0)
                    .corner(4.0, 22.0, 6.0, 22.0)
                    .line(18.0, 22.0)
                    .corner(20.0, 22.0, 20.0, 20.0)
                    .line(20.0, 7.0)
                    .line(15.0, 2.0),
                Path::start(14.0, 2.0)
                    .line(14.0, 6.0)
                    .corner(14.0, 8.0, 16.0, 8.0)
                    .line(20.0, 8.0),
            ];
            if icon == Icon::FileText {
                paths.push(Path::start(8.0, 15.0).line(16.0, 15.0));
            }
            paths
        }
        // The eye's outline is two arcs of radius 10.75 that meet at the
        // corners; the eye-off keeps the parts of them the slash leaves.
        Icon::Eye => vec![
            Path::start(2.06, 12.35)
                .line(2.0, 12.0)
                .then(Path::arc(EYE_TOP, 10.75, 202.38, 337.62))
                .line(22.0, 12.0)
                .then(Path::arc(EYE_BOTTOM, 10.75, 22.38, 157.62)),
            Path::arc(pos2(12.0, 12.0), 3.0, 0.0, 360.0),
        ],
        Icon::EyeOff => vec![
            Path::arc(EYE_TOP, 10.75, 263.2, 337.62)
                .line(22.0, 12.0)
                .then(Path::arc(EYE_BOTTOM, 10.75, 22.38, 37.76)),
            Path::arc(pos2(12.0, 12.0), 3.0, 46.1, 225.0),
            Path::arc(EYE_BOTTOM, 10.75, 59.34, 157.62)
                .line(2.0, 12.0)
                .then(Path::arc(EYE_TOP, 10.75, 202.38, 239.27)),
            Path::start(2.0, 2.0).line(22.0, 22.0),
        ],
        Icon::GridOff => vec![
            Path::rounded(3.0, 3.0, 18.0, 18.0, 2.0),
            Path::start(2.0, 2.0).line(22.0, 22.0),
        ],
        Icon::PanelBottom => vec![
            Path::rounded(3.0, 3.0, 18.0, 18.0, 2.0),
            Path::start(3.0, 15.0).line(21.0, 15.0),
        ],
        // The rule dashed 2 on, 3 off, and a small chevron under it: the
        // taskbar hides until the mouse comes.
        Icon::PanelBottomDashed => {
            let mut paths = vec![Path::rounded(3.0, 3.0, 18.0, 18.0, 2.0)];
            for x in [3.0, 8.0, 13.0, 18.0] {
                paths.push(Path::start(x, 15.0).line(x + 2.0, 15.0));
            }
            paths.push(Path::start(9.0, 19.0).line(12.0, 17.0).line(15.0, 19.0));
            paths
        }
        Icon::Mic => vec![
            Path::arc(pos2(12.0, 5.0), 3.0, 180.0, 360.0)
                .line(15.0, 12.0)
                .then(Path::arc(pos2(12.0, 12.0), 3.0, 0.0, 180.0))
                .line(9.0, 5.0),
            Path::start(19.0, 10.0)
                .line(19.0, 12.0)
                .then(Path::arc(pos2(12.0, 12.0), 7.0, 0.0, 180.0))
                .line(5.0, 10.0),
            Path::start(12.0, 19.0).line(12.0, 22.0),
        ],
        Icon::MicOff => vec![
            Path::start(12.0, 19.0).line(12.0, 22.0),
            Path::start(15.0, 9.34).line(15.0, 5.0).then(Path::arc(
                pos2(12.0, 5.0),
                3.0,
                360.0,
                206.4,
            )),
            Path::arc(pos2(12.0, 12.0), 7.0, 45.0, 180.0).line(5.0, 10.0),
            Path::start(18.89, 13.23).line(19.0, 12.0).line(19.0, 10.0),
            Path::start(2.0, 2.0).line(22.0, 22.0),
            Path::start(9.0, 9.0).line(9.0, 12.0).then(Path::arc(
                pos2(12.0, 12.0),
                3.0,
                180.0,
                45.0,
            )),
        ],
        Icon::Coffee | Icon::Cup => {
            let mut paths = vec![Path::start(16.0, 8.0)
                .corner(17.0, 8.0, 17.0, 9.0)
                .line(17.0, 17.0)
                .then(Path::arc(pos2(13.0, 17.0), 4.0, 0.0, 90.0))
                .line(7.0, 21.0)
                .then(Path::arc(pos2(7.0, 17.0), 4.0, 90.0, 180.0))
                .line(3.0, 9.0)
                .corner(3.0, 8.0, 4.0, 8.0)
                .line(18.0, 8.0)
                .then(Path::arc(pos2(18.0, 12.0), 4.0, 270.0, 450.0))
                .line(17.0, 16.0)];
            if icon == Icon::Coffee {
                for x in [6.0, 10.0, 14.0] {
                    paths.push(Path::start(x, 2.0).line(x, 4.0));
                }
            }
            paths
        }
        Icon::PinOff => vec![
            Path::start(12.0, 17.0).line(12.0, 22.0),
            Path::start(15.0, 9.34)
                .line(15.0, 7.0)
                .corner(15.0, 6.0, 16.0, 6.0)
                .corner(18.0, 6.0, 18.0, 4.0)
                .corner(18.0, 2.0, 16.0, 2.0)
                .line(7.89, 2.0),
            Path::start(9.0, 9.0)
                .line(9.0, 10.76)
                .corner(9.0, 12.0, 7.9, 12.55)
                .line(6.1, 13.45)
                .corner(5.0, 14.0, 5.0, 15.24)
                .line(5.0, 16.0)
                .corner(5.0, 17.0, 6.0, 17.0)
                .line(17.0, 17.0),
            Path::start(2.0, 2.0).line(22.0, 22.0),
        ],
        // Lucide's arrow-right-left: one arrow each way.
        Icon::ArrowRightLeft => vec![
            Path::start(16.0, 3.0).line(20.0, 7.0).line(16.0, 11.0),
            Path::start(20.0, 7.0).line(4.0, 7.0),
            Path::start(8.0, 21.0).line(4.0, 17.0).line(8.0, 13.0),
            Path::start(4.0, 17.0).line(20.0, 17.0),
        ],
        Icon::Close => vec![
            Path::start(18.0, 6.0).line(6.0, 18.0),
            Path::start(6.0, 6.0).line(18.0, 18.0),
        ],
        // Lucide's circle, and circle-dot: the same ring with a dot in it.
        Icon::Circle => vec![Path::arc(pos2(12.0, 12.0), 10.0, 0.0, 360.0)],
        Icon::CircleDot => vec![
            Path::arc(pos2(12.0, 12.0), 10.0, 0.0, 360.0),
            Path::arc(pos2(12.0, 12.0), 1.0, 0.0, 360.0),
        ],
        // Lucide's download: the shaft, the head and the tray line.
        Icon::Download => vec![
            Path::start(12.0, 3.0).line(12.0, 15.0),
            Path::start(7.0, 10.0).line(12.0, 15.0).line(17.0, 10.0),
            Path::start(5.0, 21.0).line(19.0, 21.0),
        ],
        // GitHub's own shape: a trunk with a circle at each end, and a branch
        // that leaves it for a third circle.
        Icon::GitBranch => vec![
            Path::arc(pos2(6.5, 5.0), 2.7, 0.0, 360.0),
            Path::arc(pos2(6.5, 19.0), 2.7, 0.0, 360.0),
            Path::arc(pos2(17.5, 5.0), 2.7, 0.0, 360.0),
            Path::start(6.5, 7.7).line(6.5, 16.3),
            Path::start(17.5, 7.7)
                .line(17.5, 9.5)
                .corner(17.5, 12.5, 14.5, 12.5)
                .line(6.5, 12.5),
        ],
        // Lucide's flag: the cloth, and the pole through its left edge.
        Icon::Flag => vec![
            Path::start(4.0, 15.0)
                .corner(5.0, 14.0, 8.0, 14.0)
                .corner(10.3, 14.0, 12.0, 15.0)
                .corner(13.7, 16.0, 16.0, 16.0)
                .corner(19.0, 16.0, 20.0, 15.0)
                .line(20.0, 3.0)
                .corner(19.0, 4.0, 16.0, 4.0)
                .corner(13.7, 4.0, 12.0, 3.0)
                .corner(10.3, 2.0, 8.0, 2.0)
                .corner(5.0, 2.0, 4.0, 3.0)
                .line(4.0, 15.0),
            Path::start(4.0, 22.0).line(4.0, 15.0),
        ],
        // Lucide's flag-off: the cloth is open where the stroke crosses it.
        Icon::FlagOff => vec![
            Path::start(8.0, 2.0)
                .corner(10.3, 2.0, 12.0, 3.0)
                .corner(13.7, 4.0, 16.0, 4.0)
                .corner(19.0, 4.0, 20.0, 3.0)
                .line(20.0, 14.0),
            Path::start(4.0, 22.0).line(4.0, 4.0),
            Path::start(4.0, 15.0)
                .corner(5.0, 14.0, 8.0, 14.0)
                .corner(10.3, 14.0, 12.0, 15.0)
                .corner(13.7, 16.0, 16.0, 16.0),
            Path::start(2.0, 2.0).line(22.0, 22.0),
        ],
        // Lucide's map-pin: a drop with its tip down, and a ring in it.
        Icon::MapPin => vec![
            Path::arc(pos2(12.0, 10.0), 8.0, 180.0, 360.0)
                .corner(20.0, 15.0, 12.6, 21.8)
                .corner(12.0, 22.2, 11.4, 21.8)
                .corner(4.0, 15.0, 4.0, 10.0),
            Path::arc(pos2(12.0, 10.0), 3.0, 0.0, 360.0),
        ],
        Icon::Check => vec![Path::start(20.0, 6.0).line(9.0, 17.0).line(4.0, 12.0)],
        Icon::Globe => vec![
            Path::arc(pos2(12.0, 12.0), 10.0, 0.0, 360.0),
            Path::ellipse(pos2(12.0, 12.0), 4.5, 10.0),
            Path::start(2.0, 12.0).line(22.0, 12.0),
        ],
    }
}

/// The icon's lines as points in a square of `side` pixels, for drawing
/// it somewhere egui does not paint, such as an on-screen panel.
pub fn outline(icon: Icon, side: f32) -> Vec<Vec<(f32, f32)>> {
    let scale = side / 24.0;
    paths(icon)
        .into_iter()
        .map(|path| {
            path.points
                .into_iter()
                .map(|point| (point.x * scale, point.y * scale))
                .collect()
        })
        .collect()
}

/// Lucide's stroke is 2 units wide on its 24-unit grid; it scales with the
/// icon rather than snapping, so a 13 px icon keeps its drawn weight.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, colour: Color32) {
    paint_weighted(painter, rect, icon, colour, 2.0);
}

/// The top and bottom colour of the tile behind an icon in themes with
/// icon tiles: one fixed pair per kind of thing the icon stands for.
pub fn tile_colours(icon: Icon) -> (Color32, Color32) {
    let pair = |top: u32, bottom: u32| (rgb(top), rgb(bottom));
    match icon {
        Icon::FolderOpen | Icon::ExternalLink | Icon::Search => pair(0x9aa3ad, 0x646d78),
        Icon::Check | Icon::Refresh => pair(0x47c98a, 0x1f955a),
        Icon::Terminal | Icon::Keyboard | Icon::Monitor => pair(0xad86f5, 0x7448d6),
        Icon::Calculator => pair(0x34c7bb, 0x128a83),
        Icon::Lightbulb => pair(0xf2bd68, 0xc4852a),
        Icon::Globe => pair(0x55b4f5, 0x1f73c8),
        _ => pair(0x5b9cff, 0x2f63d8),
    }
}

const fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

/// `icon` in white on its coloured tile: a top-to-bottom gradient with
/// rounded corners, a faint light ring inside the edge and a soft shadow
/// under the glyph. `glyph` is the icon's own square inside `tile`.
pub fn paint_on_tile(painter: &Painter, tile: Rect, glyph: Rect, icon: Icon, radius: f32) {
    if icon == Icon::Deck {
        paint_deck(painter, tile);
        return;
    }
    let (top, bottom) = tile_colours(icon);
    painter.add(gradient_rect(tile, radius, top, bottom));
    painter.rect_stroke(
        tile,
        radius.round() as u8,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 36)),
        StrokeKind::Inside,
    );
    let weight = if glyph.width() >= 32.0 { 1.5 } else { 2.0 };
    paint_weighted(
        painter,
        glyph.translate(vec2(0.0, 1.0)),
        icon,
        Color32::from_rgba_unmultiplied(0, 0, 0, 64),
        weight,
    );
    paint_weighted(painter, glyph, icon, Color32::WHITE, weight);
}

/// The cards of Fleet's icon on its 32 unit grid: x, y, width,
/// height, corner, colour (design artifact v93, section 25, "Fanned deck").
const DECK: [(f32, f32, f32, f32, f32, u32); 5] = [
    (10.0, 2.0, 20.0, 14.0, 3.0, 0xa8743a),
    (6.0, 6.0, 22.0, 16.0, 3.0, 0xc98f4c),
    (2.0, 12.0, 24.0, 18.0, 4.0, 0xe1ad66),
    (6.0, 16.0, 14.0, 4.0, 2.0, 0x1c1a19),
    (6.0, 22.0, 10.0, 4.0, 2.0, 0x1c1a19),
];

/// Fleet's icon in its own colours, filling `rect`, with no tile.
pub fn paint_deck(painter: &Painter, rect: Rect) {
    let unit = rect.width().min(rect.height()) / 32.0;
    let origin = rect.center() - vec2(16.0, 16.0) * unit;
    for (x, y, width, height, corner, colour) in DECK {
        let card = Rect::from_min_size(origin + vec2(x, y) * unit, vec2(width, height) * unit);
        painter.rect_filled(card, corner * unit, rgb(colour));
    }
}

/// A rounded rectangle filled from `top` to `bottom`, as a fan of
/// triangles: egui fills shapes with one colour only.
fn gradient_rect(rect: Rect, radius: f32, top: Color32, bottom: Color32) -> Mesh {
    const STEPS: usize = 6;
    let radius = radius.clamp(0.0, rect.width().min(rect.height()) / 2.0);
    let corners = [
        (pos2(rect.right() - radius, rect.top() + radius), -90.0_f32),
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (pos2(rect.left() + radius, rect.bottom() - radius), 90.0),
        (pos2(rect.left() + radius, rect.top() + radius), 180.0),
    ];
    let colour_at = |y: f32| {
        let t = ((y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
        let channel =
            |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
        Color32::from_rgb(
            channel(top.r(), bottom.r()),
            channel(top.g(), bottom.g()),
            channel(top.b(), bottom.b()),
        )
    };
    let mut mesh = Mesh::default();
    let centre = rect.center();
    mesh.vertices.push(Vertex {
        pos: centre,
        uv: WHITE_UV,
        color: colour_at(centre.y),
    });
    for (corner, start) in corners {
        for step in 0..=STEPS {
            let angle = (start + 90.0 * step as f32 / STEPS as f32).to_radians();
            let pos = corner + vec2(angle.cos(), angle.sin()) * radius;
            mesh.vertices.push(Vertex {
                pos,
                uv: WHITE_UV,
                color: colour_at(pos.y),
            });
        }
    }
    let around = mesh.vertices.len() as u32 - 1;
    for index in 0..around {
        mesh.add_triangle(0, 1 + index, 1 + (index + 1) % around);
    }
    mesh
}

/// The same icon with a lighter or heavier line, in Lucide's 24-unit grid.
/// Large icons use 1.5, because 2 looks clumsy at 40 px.
pub fn paint_weighted(painter: &Painter, rect: Rect, icon: Icon, colour: Color32, weight: f32) {
    if icon == Icon::Deck {
        // Fleet's picture keeps its own colours in every theme.
        paint_deck(painter, rect);
        return;
    }
    let scale = rect.width().min(rect.height()) / 24.0;
    let stroke = Stroke::new(weight * scale, colour);
    for path in paths(icon) {
        let points = path
            .points
            .into_iter()
            .map(|point| rect.min + point.to_vec2() * scale)
            .collect();
        painter.line(points, stroke);
    }
}

pub fn show(ui: &mut Ui, icon: Icon, size: f32, colour: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect, icon, colour);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gradient_tile_runs_from_the_top_colour_to_the_bottom_colour() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(24.0, 24.0));
        let (top, bottom) = tile_colours(Icon::Calculator);
        let mesh = gradient_rect(rect, 6.0, top, bottom);
        assert_eq!(mesh.vertices.len(), 1 + 4 * 7);
        assert_eq!(mesh.indices.len(), 3 * 4 * 7);
        for vertex in &mesh.vertices {
            assert!(rect.expand(0.01).contains(vertex.pos));
        }
        let highest = mesh
            .vertices
            .iter()
            .min_by(|a, b| a.pos.y.total_cmp(&b.pos.y))
            .unwrap();
        let lowest = mesh
            .vertices
            .iter()
            .max_by(|a, b| a.pos.y.total_cmp(&b.pos.y))
            .unwrap();
        assert_eq!(highest.color, top);
        assert_eq!(lowest.color, bottom);
        assert_ne!(tile_colours(Icon::Globe), tile_colours(Icon::FolderOpen));
    }

    #[test]
    fn named_icons_are_found_by_their_lucide_name_in_any_case() {
        assert_eq!(Icon::named("tag"), Some(Icon::Tag));
        assert_eq!(Icon::named(" Layout-Grid "), Some(Icon::LayoutGrid));
        assert_eq!(Icon::named("COPY"), Some(Icon::Copy));
        assert_eq!(Icon::named("pin"), Some(Icon::Pin));
        assert_eq!(Icon::named("pin-off"), Some(Icon::PinOff));
        assert_eq!(Icon::named("download"), Some(Icon::Download));
        assert_eq!(Icon::named("Mic-Off"), Some(Icon::MicOff));
        assert_eq!(Icon::named("circle"), Some(Icon::Circle));
        assert_eq!(Icon::named("Circle-Dot"), Some(Icon::CircleDot));
        assert_eq!(Icon::named("file-text"), Some(Icon::FileText));
        assert_eq!(
            Icon::named("panel-bottom-dashed"),
            Some(Icon::PanelBottomDashed)
        );
        assert_eq!(Icon::named("no-such-icon"), None);
        assert_eq!(Icon::named(""), None);
        for (name, icon) in Icon::NAMED {
            assert_eq!(Icon::named(name), Some(icon), "{name}");
            assert_eq!(name, name.to_lowercase(), "lucide names are lower case");
        }
    }

    #[test]
    fn the_pencil_stays_inside_the_24_unit_box_and_closes() {
        let paths = paths(Icon::Pencil);
        assert_eq!(paths.len(), 2);
        for point in paths.iter().flat_map(|path| &path.points) {
            assert!((0.0..=24.0).contains(&point.x), "{point:?}");
            assert!((0.0..=24.0).contains(&point.y), "{point:?}");
        }
        let outline = &paths[0].points;
        let (first, last) = (outline[0], outline[outline.len() - 1]);
        assert!(first.distance(last) < 0.05, "{first:?} {last:?}");
    }

    #[test]
    fn the_tag_stays_inside_the_24_unit_box_and_has_its_hole() {
        let paths = paths(Icon::Tag);
        assert_eq!(paths.len(), 2);
        for point in paths.iter().flat_map(|path| &path.points) {
            assert!((0.0..=24.0).contains(&point.x), "{point:?}");
            assert!((0.0..=24.0).contains(&point.y), "{point:?}");
        }
        let outline = &paths[0].points;
        assert_eq!(outline.first(), outline.last(), "the outline is closed");
        let hole = &paths[1].points;
        assert_eq!(hole.len(), 2, "a one-point path would draw nothing");
        assert!(hole
            .iter()
            .all(|p| (p.y - 7.5).abs() < 0.01 && (p.x - 7.5).abs() <= 0.5));
    }

    const EVERY_ICON: [Icon; 55] = [
        Icon::Search,
        Icon::ChevronDown,
        Icon::ChevronRight,
        Icon::ArrowLeft,
        Icon::ArrowRight,
        Icon::Refresh,
        Icon::ExternalLink,
        Icon::FolderOpen,
        Icon::Calculator,
        Icon::Globe,
        Icon::Terminal,
        Icon::Monitor,
        Icon::Lightbulb,
        Icon::Close,
        Icon::Check,
        Icon::Keyboard,
        Icon::LayoutGrid,
        Icon::RotateCcw,
        Icon::TriangleAlert,
        Icon::Ellipsis,
        Icon::CircleHelp,
        Icon::Settings,
        Icon::Sparkles,
        Icon::Deck,
        Icon::Clock,
        Icon::Pin,
        Icon::Info,
        Icon::Trash,
        Icon::Loader,
        Icon::Grip,
        Icon::Copy,
        Icon::ArrowRightLeft,
        Icon::Tag,
        Icon::Pencil,
        Icon::Moon,
        Icon::Sun,
        Icon::FileText,
        Icon::File,
        Icon::Eye,
        Icon::EyeOff,
        Icon::GridOff,
        Icon::PanelBottom,
        Icon::PanelBottomDashed,
        Icon::Mic,
        Icon::MicOff,
        Icon::Coffee,
        Icon::Cup,
        Icon::PinOff,
        Icon::Download,
        Icon::Circle,
        Icon::CircleDot,
        Icon::GitBranch,
        Icon::Flag,
        Icon::FlagOff,
        Icon::MapPin,
    ];

    #[test]
    fn every_icon_draws_at_least_one_line_inside_the_24_unit_box() {
        for icon in EVERY_ICON {
            let paths = paths(icon);
            assert!(!paths.is_empty(), "{icon:?} draws nothing");
            for path in &paths {
                assert!(!path.points.is_empty(), "{icon:?} has an empty path");
                for point in &path.points {
                    assert!((0.0..=24.0).contains(&point.x), "{icon:?} {point:?}");
                    assert!((0.0..=24.0).contains(&point.y), "{icon:?} {point:?}");
                }
            }
        }
    }

    #[test]
    fn every_named_icon_is_drawn_and_every_toggle_pair_differs() {
        for (name, icon) in Icon::NAMED {
            assert!(EVERY_ICON.contains(&icon), "{name}");
        }
        for (on, off) in [
            (Icon::Moon, Icon::Sun),
            (Icon::FileText, Icon::File),
            (Icon::Eye, Icon::EyeOff),
            (Icon::LayoutGrid, Icon::GridOff),
            (Icon::PanelBottomDashed, Icon::PanelBottom),
            (Icon::MicOff, Icon::Mic),
            (Icon::Coffee, Icon::Cup),
            (Icon::Pin, Icon::PinOff),
            (Icon::CircleDot, Icon::Circle),
            (Icon::Flag, Icon::FlagOff),
        ] {
            assert_ne!(outline(on, 24.0), outline(off, 24.0), "{on:?} {off:?}");
        }
    }

    #[test]
    fn the_moon_closes_where_it_starts() {
        let moon = &paths(Icon::Moon)[0].points;
        let (first, last) = (moon[0], moon[moon.len() - 1]);
        assert!(first.distance(last) < 0.05, "{first:?} {last:?}");
        assert!(first.distance(pos2(12.0, 3.0)) < 0.05, "{first:?}");
    }

    #[test]
    fn an_outline_scales_the_24_unit_grid_to_the_wanted_side() {
        for icon in EVERY_ICON {
            let small = outline(icon, 12.0);
            let big = outline(icon, 48.0);
            assert_eq!(small.len(), big.len(), "{icon:?}");
            for (a, b) in small.iter().zip(&big) {
                assert_eq!(a.len(), b.len(), "{icon:?}");
                for (p, q) in a.iter().zip(b) {
                    assert!((p.0 * 4.0 - q.0).abs() < 0.001, "{icon:?}");
                    assert!((p.1 * 4.0 - q.1).abs() < 0.001, "{icon:?}");
                    assert!((0.0..=12.0).contains(&p.0) && (0.0..=12.0).contains(&p.1));
                }
            }
        }
        let close = outline(Icon::Close, 24.0);
        assert_eq!(close.len(), 2, "a cross is two strokes");
    }

    #[test]
    fn every_icon_has_a_tile_colour_pair_lighter_on_top_for_the_named_kinds() {
        for icon in EVERY_ICON {
            let (top, bottom) = tile_colours(icon);
            assert_ne!(top, bottom, "{icon:?}");
        }
        assert_eq!(tile_colours(Icon::Check), tile_colours(Icon::Refresh));
        assert_eq!(tile_colours(Icon::Terminal), tile_colours(Icon::Monitor));
        assert_eq!(tile_colours(Icon::Pin), tile_colours(Icon::Info));
        assert_eq!(rgb(0x112233), Color32::from_rgb(0x11, 0x22, 0x33));
    }
}
