//! The fish. Each colour level is its own kind, from a small minnow to a big
//! game fish. The body and fins take the theme's color of the level; shading,
//! stripes and eyes are see-through black and white laid on top, so every theme
//! keeps its own colors.
use std::fmt::Write;

struct Kind {
    body: &'static str,
    /// Swings around `hinge`, where it joins the body.
    tail: &'static str,
    hinge: f64,
    /// Back and belly fins.
    fins: &'static str,
    /// Stripes, as see-through white lines.
    marks: &'static str,
    /// x of the eye.
    eye: f64,
    /// Seconds for one beat of the tail: small fish beat faster.
    beat: f64,
}

const KINDS: [Kind; 5] = [
    // minnow
    Kind {
        body: "M8 0C5.5 -2.8 -1 -3.2 -6 -.8V.8C-1 3.2 5.5 2.8 8 0Z",
        tail: "M-5.5 0L-10.5 -3.4Q-8.6 0 -10.5 3.4Z",
        hinge: -5.5,
        fins: "M1.5 -2.3L-2 -4.4L-2.6 -2.2Z",
        marks: "M-5 0H4",
        eye: 5.0,
        beat: 0.45,
    },
    // sardine
    Kind {
        body: "M9.5 0C7 -3.6 -1 -4.2 -6.5 -1V1C-1 4.2 7 3.6 9.5 0Z",
        tail: "M-6 0L-11.5 -4.2L-9.4 0L-11.5 4.2Z",
        hinge: -6.0,
        fins: "M2.5 -3L-1 -5.8L-2.8 -3ZM-1 3L-4 4.8L-3.6 2.2Z",
        marks: "M-5.5 -.6Q1 -1.8 5 -1",
        eye: 6.2,
        beat: 0.55,
    },
    // reef fish
    Kind {
        body: "M8.5 0C6.5 -5.4 -2 -6.4 -6 -1.2V1.2C-2 6.4 6.5 5.4 8.5 0Z",
        tail: "M-5.5 0L-10.8 -4.8Q-9 0 -10.8 4.8Z",
        hinge: -5.5,
        fins: "M4 -4Q0 -8.6 -4.4 -3.4ZM2.5 4.2Q-1 8 -4.4 3.2Z",
        marks: "M2.2 -4.4Q.6 0 2.2 4.4M-1.8 -4.3Q-3.4 0 -1.8 4.3",
        eye: 5.4,
        beat: 0.7,
    },
    // fantail
    Kind {
        body: "M8.5 0C7.5 -4.8 0 -6 -5.5 -1.3V1.3C0 6 7.5 4.8 8.5 0Z",
        tail: "M-5 0C-7.5 -2 -9.5 -7 -14 -6Q-10.5 -2 -11 0Q-10.5 2 -14 6C-9.5 7 -7.5 2 -5 0Z",
        hinge: -5.0,
        fins: "M4.5 -4.2Q1.5 -9 -4.5 -7Q-2.2 -5 -2.2 -3.6ZM2 4.2Q0 8 -4 6.6Q-2.4 5 -2.4 3.2Z",
        marks: "M-3.5 -1.6Q-1 -.2 -3.5 1.6M-.8 -3Q1.8 -.2 -.8 3",
        eye: 5.4,
        beat: 0.9,
    },
    // tuna
    Kind {
        body: "M11.5 0C8.5 -4.6 0 -5.8 -7.5 -.9V.9C0 5.2 8.5 4.2 11.5 0Z",
        tail: "M-7 0L-12 -6.8Q-9.6 -1 -10 0Q-9.6 1 -12 6.8Z",
        hinge: -7.0,
        fins: "M4.5 -4.3L-.5 -8.4L-1.6 -4.2ZM-3 -3.4L-4.6 -5L-4.8 -2.6ZM0 4.2L-3.6 7L-3.4 3.2ZM-4.6 2.6L-5.8 4.2L-6 1.8Z",
        marks: "M-6 .2Q1 1.8 7 .8",
        eye: 7.8,
        beat: 0.75,
    },
];

/// Scale of a fish of a colour level.
pub fn size(level: usize) -> f64 {
    0.62 + 0.09 * level as f64
}

/// The fish of every level, to be drawn with [`fish`].
pub fn defs() -> String {
    // dark back, pale belly
    let mut s = String::from(
        r##"<defs><linearGradient id="fish-shade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000" stop-opacity=".38"/><stop offset=".45" stop-color="#000" stop-opacity="0"/><stop offset=".62" stop-color="#fff" stop-opacity=".12"/><stop offset="1" stop-color="#fff" stop-opacity=".65"/></linearGradient>"##,
    );
    for (i, k) in KINDS.iter().enumerate() {
        let level = i + 1;
        let Kind {
            body,
            tail,
            hinge,
            fins,
            marks,
            eye,
            beat,
        } = k;
        // the thin pale edge keeps a dark fish visible in dark water
        let _ = write!(
            s,
            r##"<g id="fish{level}" transform="scale({:.2})"><g class="l{level}" style="stroke:var(--text)" stroke-width=".5" stroke-opacity=".45"><path d="{tail}" fill-opacity=".85"><animateTransform attributeName="transform" type="rotate" values="-11 {hinge} 0;11 {hinge} 0;-11 {hinge} 0" dur="{beat}s" repeatCount="indefinite"/></path><path d="{fins}" fill-opacity=".8"/><path d="{body}"/></g><path d="{body}" fill="url(#fish-shade)"/><path d="{marks}" fill="none" stroke="#fff" stroke-width=".8" stroke-linecap="round" opacity=".5"/><path d="M{:.1} -2.6Q{:.1} 0 {:.1} 2.6" fill="none" stroke="#000" stroke-width=".5" opacity=".4"/><path class="l{level}" d="M2.4 .8Q.6 4.6 -2.4 3.8Q-.8 2 2.4 .8Z" style="stroke:#000" stroke-width=".4" stroke-opacity=".35"/><circle cx="{eye}" cy="-.9" r="1.5" fill="#fff"/><circle cx="{:.1}" cy="-.9" r=".9" fill="#0b1020"/><circle cx="{:.1}" cy="-1.3" r=".3" fill="#fff"/></g>"##,
            size(level),
            eye - 2.2,
            eye - 3.6,
            eye - 2.2,
            eye + 0.3,
            eye + 0.55,
        );
    }
    s.push_str("</defs>");
    s
}

/// A fish of this level facing right, centred on the origin.
pub fn fish(level: usize) -> String {
    format!(r##"<use href="#fish{}"/>"##, level.clamp(1, KINDS.len()))
}
