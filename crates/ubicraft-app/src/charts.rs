//! Native `egui::Painter` multi-series chart for the 15-year UBI/UHI simulator.

use crate::i18n;
use craft_i18n::Lang;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use ubicraft_core::SimulationReport;

/// Render the 15-year trajectory curves (Abundance, Purchasing Power, Bot Displacement, Inflation).
pub fn render_transition_chart(
    ui: &mut egui::Ui,
    report: &SimulationReport,
    lang: Lang,
    dark_mode: bool,
) {
    if report.years.len() < 2 {
        return;
    }

    let desired = Vec2::new(ui.available_width().max(320.0), 200.0);
    let (rect, _resp) = ui.allocate_exact_size(desired, egui::Sense::hover());
    let painter = ui.painter_at(rect);

    let bg = if dark_mode {
        Color32::from_rgb(24, 28, 36)
    } else {
        Color32::from_rgb(245, 247, 250)
    };
    let grid_col = if dark_mode {
        Color32::from_rgb(50, 56, 68)
    } else {
        Color32::from_rgb(210, 216, 224)
    };
    let text_col = if dark_mode {
        Color32::from_rgb(215, 222, 232)
    } else {
        Color32::from_rgb(35, 42, 54)
    };

    painter.rect_filled(rect, 6.0, bg);
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, grid_col),
        egui::StrokeKind::Inside,
    );

    let pad_l = 44.0;
    let pad_r = 14.0;
    let pad_t = 16.0;
    let pad_b = 24.0;
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + pad_l, rect.top() + pad_t),
        Pos2::new(rect.right() - pad_r, rect.bottom() - pad_b),
    );

    let max_y = report
        .years
        .iter()
        .map(|r| r.abundance_index.max(r.purchasing_power_index))
        .fold(220.0_f64, f64::max);

    // Horizontal grid lines + UHI=200 threshold line
    for step in 0..=4 {
        let frac = step as f32 / 4.0;
        let y = plot.bottom() - frac * plot.height();
        painter.line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            Stroke::new(0.8, grid_col),
        );
        let val = max_y * f64::from(frac);
        painter.text(
            Pos2::new(rect.left() + 6.0, y),
            egui::Align2::LEFT_CENTER,
            format!("{val:.0}"),
            egui::FontId::monospace(10.0),
            text_col,
        );
    }

    let uhi_frac = (200.0 / max_y).clamp(0.0, 1.0) as f32;
    let uhi_y = plot.bottom() - uhi_frac * plot.height();
    let uhi_col = if dark_mode {
        Color32::from_rgb(245, 196, 81)
    } else {
        Color32::from_rgb(176, 118, 0)
    };
    painter.line_segment(
        [
            Pos2::new(plot.left(), uhi_y),
            Pos2::new(plot.right(), uhi_y),
        ],
        Stroke::new(1.2, uhi_col),
    );
    painter.text(
        Pos2::new(plot.right() - 4.0, uhi_y - 8.0),
        egui::Align2::RIGHT_BOTTOM,
        "UHI = 200",
        egui::FontId::monospace(10.0),
        uhi_col,
    );

    let count = (report.years.len() - 1) as f32;
    let map_pt = |idx: usize, val: f64| -> Pos2 {
        let x = plot.left() + (idx as f32 / count) * plot.width();
        let y = plot.bottom() - ((val / max_y).clamp(0.0, 1.0) as f32) * plot.height();
        Pos2::new(x, y)
    };

    let abundance_col = if dark_mode {
        Color32::from_rgb(80, 220, 160)
    } else {
        Color32::from_rgb(16, 138, 92)
    };
    let pp_col = if dark_mode {
        Color32::from_rgb(96, 178, 255)
    } else {
        Color32::from_rgb(22, 98, 190)
    };
    let disp_col = if dark_mode {
        Color32::from_rgb(210, 145, 255)
    } else {
        Color32::from_rgb(122, 54, 178)
    };
    let infl_col = if dark_mode {
        Color32::from_rgb(255, 112, 112)
    } else {
        Color32::from_rgb(196, 38, 38)
    };

    let draw_series = |pts: Vec<Pos2>, col: Color32, width: f32| {
        for pair in pts.windows(2) {
            painter.line_segment([pair[0], pair[1]], Stroke::new(width, col));
        }
    };

    let abundance_pts: Vec<Pos2> = report
        .years
        .iter()
        .enumerate()
        .map(|(i, r)| map_pt(i, r.abundance_index))
        .collect();
    let pp_pts: Vec<Pos2> = report
        .years
        .iter()
        .enumerate()
        .map(|(i, r)| map_pt(i, r.purchasing_power_index))
        .collect();
    let disp_pts: Vec<Pos2> = report
        .years
        .iter()
        .enumerate()
        .map(|(i, r)| map_pt(i, r.displacement_pct))
        .collect();
    let infl_pts: Vec<Pos2> = report
        .years
        .iter()
        .enumerate()
        .map(|(i, r)| map_pt(i, r.inflation_pressure_pct.max(0.0) * 10.0))
        .collect();

    draw_series(abundance_pts, abundance_col, 2.2);
    draw_series(pp_pts, pp_col, 2.0);
    draw_series(disp_pts, disp_col, 1.6);
    draw_series(infl_pts, infl_col, 1.6);

    // X-axis endpoints
    if let (Some(first), Some(last)) = (report.years.first(), report.years.last()) {
        painter.text(
            Pos2::new(plot.left(), rect.bottom() - 6.0),
            egui::Align2::LEFT_BOTTOM,
            format!("{}", first.year),
            egui::FontId::monospace(10.0),
            text_col,
        );
        painter.text(
            Pos2::new(plot.right(), rect.bottom() - 6.0),
            egui::Align2::RIGHT_BOTTOM,
            format!("{}", last.year),
            egui::FontId::monospace(10.0),
            text_col,
        );
    }

    // Compact legend line below chart
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(abundance_col, i18n::tr(lang, "ui.chart.abundance"));
        ui.separator();
        ui.colored_label(pp_col, i18n::tr(lang, "ui.chart.pp"));
        ui.separator();
        ui.colored_label(disp_col, i18n::tr(lang, "ui.chart.displacement"));
        ui.separator();
        ui.colored_label(infl_col, i18n::tr(lang, "ui.chart.inflation"));
    });
}
