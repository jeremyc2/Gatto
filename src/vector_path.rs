//! Convert cached vector outlines through GPUI's public, opaque path API.
use gpui_kit::{FillOptions, FillRule, Path, PathBuilder, PathStyle, Pixels, Point};

pub fn build(
    path: &tiny_skia::Path,
    fill_rule: FillRule,
    at: impl Fn(tiny_skia::Point) -> Point<Pixels>,
) -> Option<Path> {
    let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions { fill_rule }));
    for segment in path.segments() {
        match segment {
            tiny_skia::PathSegment::MoveTo(p) => builder.move_to(at(p)),
            tiny_skia::PathSegment::LineTo(p) => builder.line_to(at(p)),
            tiny_skia::PathSegment::QuadTo(c, p) => builder.curve_to(at(p), at(c)),
            tiny_skia::PathSegment::CubicTo(a, b, p) => {
                builder.cubic_bezier_to(at(p), at(a), at(b))
            }
            tiny_skia::PathSegment::Close => builder.close(),
        }
    }
    builder.build().ok()
}
