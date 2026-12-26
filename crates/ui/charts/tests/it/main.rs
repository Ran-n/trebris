/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:47:11.732494
+ Revised: 	2026/12/26 23:27:53.886814
*/

//! What the graphs draw.

use trebris_ui_charts::{Band, Column, Columns, Line, Lines, Look, Pair, Size, Stream, Year};
use trebris_ui_charts::{dial, fall, lines, pairs, spark, streams, years};

const WIDE: Size = Size {
    width: 800.0,
    height: 200.0,
};
const PHONE: Size = Size {
    width: 330.0,
    height: 200.0,
};

fn whole(value: f64) -> String {
    format!("{value:.0}")
}

fn column(label: &str, value: f64) -> Column {
    Column {
        label: label.to_owned(),
        value,
        short: format!("s{value}"),
        exact: format!("x{value}"),
        title: String::new(),
    }
}

/// Every number in the drawing has to be one, and every mark inside the graph.
fn sound(svg: &str) {
    assert!(!svg.contains("NaN") && !svg.contains("inf"), "{svg}");
}

fn heights(svg: &str) -> Vec<f64> {
    let after = |part: &str| part.split('"').next().and_then(|text| text.parse().ok());
    svg.split(r#" height=""#).skip(1).filter_map(after).collect()
}

fn line<'a>(line: &'a [Line], labels: &'a [String]) -> Lines<'a> {
    Lines {
        lines: line,
        labels,
        short: &whole,
        exact: &whole,
        from_zero: false,
        band: None,
        reference: None,
        look: Look::Card,
    }
}

fn values(name: &str, values: &[f64]) -> Line {
    Line {
        name: name.to_owned(),
        values: values.to_vec(),
        ink: "var(--mine)",
        shaded: true,
    }
}

#[test]
fn a_line_says_every_point_to_the_pointer() {
    let labels = ["Jan", "Feb", "Mar"].map(str::to_owned);
    let svg = lines(WIDE, &line(&[values("", &[10.0, 30.0, 20.0])], &labels));
    sound(&svg);
    assert!(svg.contains("&lt;b&gt;Feb&lt;/b&gt;&lt;br&gt;30"), "{svg}");
}

#[test]
fn odd_lines_draw_without_broken_numbers() {
    let labels = ["now".to_owned()];
    for points in [vec![], vec![5.0], vec![0.0, 0.0, 0.0], vec![-3.0, 4.0], vec![7.0; 40]] {
        let lines_ = [values("a", &points)];
        let svg = lines(PHONE, &line(&lines_, &labels));
        sound(&svg);
        assert_eq!(svg.is_empty(), points.is_empty());
    }
}

#[test]
fn a_band_and_a_goal_are_inside_the_graph() {
    let line_ = [values("", &[10.0, 20.0])];
    let mut graph = line(&line_, &[]);
    graph.band = Some(Band {
        high: vec![10.0, 50.0],
        low: vec![10.0, 15.0],
    });
    graph.reference = Some(trebris_ui_charts::Reference {
        at: 90.0,
        label: "Goal <90>".to_owned(),
    });
    let svg = lines(WIDE, &graph);
    sound(&svg);
    assert!(svg.contains("Goal &lt;90&gt;"), "{svg}");
    assert!(
        !svg.contains("H-") && !svg.contains(" -"),
        "nothing is drawn above the top: {svg}"
    );
}

#[test]
fn what_a_person_types_never_becomes_markup() {
    let name = r#"<img src=x onerror="alert(1)">"#;
    let svg = Columns {
        columns: &[column(name, 5.0)],
        axis: None,
        usual: None,
    }
    .draw(WIDE);
    assert!(!svg.contains("<img"), "{svg}");
    let tip = svg.split("data-tip=\"").nth(1).and_then(|rest| rest.split('"').next());
    // the page undoes one layer when it reads the attribute, and the tip is then markup
    let tip = tip
        .expect("a tip")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&");
    assert!(!tip.contains("<img"), "{tip}");
}

#[test]
fn few_names_are_written_when_they_do_not_fit() {
    let columns: Vec<_> = (0..24).map(|at| column(&format!("n{at}"), f64::from(at))).collect();
    let names = |size| {
        Columns {
            columns: &columns,
            axis: Some(&whole),
            usual: Some(9.0),
        }
        .draw(size)
        .matches("text-anchor=\"middle\"")
        .count()
    };
    assert_eq!(
        (
            names(Size {
                width: 1000.0,
                height: 150.0
            }),
            names(PHONE)
        ),
        (24, 8)
    );
}

#[test]
fn steps_go_from_total_to_total() {
    let columns = [
        column("Start", 100.0),
        column("Up", 50.0),
        column("Down", -20.0),
        column("Now", 130.0),
    ];
    let svg = fall(WIDE, &columns);
    sound(&svg);
    assert_eq!(
        svg.matches(r#"stroke="var(--line)""#).count(),
        3,
        "a joint between each two"
    );
    assert!(svg.contains(r#"fill="var(--out)""#) && svg.contains(r#"fill="var(--mine)""#));
    assert!(fall(WIDE, &columns[..1]).is_empty());
    sound(&fall(PHONE, &[column("a", 0.0), column("b", 0.0)]));
    sound(&fall(
        PHONE,
        &[column("a", -100.0), column("b", 30.0), column("c", -70.0)],
    ));
}

#[test]
fn both_sides_of_the_streams_are_as_tall() {
    let stream = |name: &str, value, is_mine| Stream {
        name: name.to_owned(),
        value,
        short: whole(value),
        rows: vec![],
        is_mine,
    };
    let sources = [stream("Salary", 2000.0, false), stream("Rent", 500.0, false)];
    let ends = [stream("Kept", 1500.0, true), stream("Food", 1000.0, false)];
    let svg = streams(WIDE, &sources, &ends, "2500");
    sound(&svg);
    let nodes = heights(&svg);
    assert_eq!(nodes.len(), 5);
    assert!(
        (nodes[0] + nodes[1] - nodes[2]).abs() < 0.3 && (nodes[3] + nodes[4] - nodes[2]).abs() < 0.3,
        "{nodes:?}"
    );
    assert!(streams(WIDE, &sources, &[], "0").is_empty());
}

#[test]
fn a_loan_is_paid_off_under_its_interest() {
    let year = |year, is_ahead| Year {
        year,
        paid_off: 3000.0,
        interest: 1000.0,
        is_ahead,
        rows: vec![],
    };
    let svg = years(WIDE, &[year(2026, false), year(2027, true)], &whole);
    sound(&svg);
    assert_eq!(svg.matches(r#"<g opacity="0.55">"#).count(), 1);
    let pair = Pair {
        label: "Dec".into(),
        mine: 0.0,
        out: 0.0,
        title: "December".into(),
        rows: vec![],
    };
    sound(&pairs(PHONE, &[pair], &whole));
}

#[test]
fn the_dial_fills_with_what_is_owned() {
    let gold = |part| dial(part, "50 %", "yours").matches("#CDB67C").count();
    assert_eq!([gold(0.0), gold(0.5), gold(1.0), gold(1.7)], [0, 30, 60, 60]);
    assert!(spark(&[1.0]).is_empty());
    sound(&spark(&[2.0, 2.0]));
}

#[test]
fn the_first_day_names_each_value_of_the_axis_once() {
    let first = [values("", &[1580.5])];
    let labels = ["26 Dec".to_owned()];
    let thousands = |value: f64| format!("{:.1}k", value / 1000.0);
    let svg = lines(
        WIDE,
        &Lines {
            short: &thousands,
            ..line(&first, &labels)
        },
    );
    sound(&svg);
    let names: Vec<_> = svg
        .split("</text>")
        .filter_map(|part| part.rsplit('>').next())
        .filter(|name| name.ends_with('k'))
        .collect();
    let mut once = names.clone();
    once.dedup();
    assert_eq!(names, once);
    assert!(names.len() > 1, "{names:?}");
}
