//! Expression features added for asset scripting: indexing, inline if, comparisons,
//! and/or/not, and list comprehensions with nested `for` and `if` filters.

use sculta_core::invariants::MeshInvariants;
use sculta_core::Scene;
use sculta_lang::{eval_script, Dialect};

fn run(src: &str) -> Scene {
    let mut s = Scene::new();
    let obs = eval_script(&mut s, Dialect::Pipe, src).unwrap_or_else(|e| panic!("{src}\n-> {e}"));
    assert!(obs.ok, "{}", obs.text);
    s
}

fn scalar(s: &Scene, name: &str) -> f64 {
    s.get_scalar(name)
        .unwrap_or_else(|| panic!("no scalar {name}"))
}

fn volume(s: &Scene, part: &str) -> f64 {
    MeshInvariants::compute(s.get_part(part).unwrap()).volume
}

#[test]
fn indexing_lists_nested_and_negative() {
    let s = run("xs = [10, 20, 30]\na = xs[0]\nb = xs[-1]\npts = [(1, 2), (3, 4)]\nc = pts[1][0]\nd = len(\"abc\"[1])");
    assert_eq!(scalar(&s, "a"), 10.0);
    assert_eq!(scalar(&s, "b"), 30.0);
    assert_eq!(scalar(&s, "c"), 3.0);
    assert_eq!(scalar(&s, "d"), 1.0);
}

#[test]
fn index_out_of_range_is_an_error() {
    let mut s = Scene::new();
    let err = eval_script(&mut s, Dialect::Pipe, "xs = [1, 2]\na = xs[5]").unwrap_err();
    assert!(err.contains("range"), "{err}");
}

#[test]
fn inline_if_picks_branch_and_is_lazy() {
    let s = run("w = 3\na = 1 if w > 2 else 0\nb = 1 if w < 2 else 0\nxs = [1]\nc = xs[5] if w < 0 else 7\nd = 1 if w > 5 else 2 if w > 2 else 3");
    assert_eq!(scalar(&s, "a"), 1.0);
    assert_eq!(scalar(&s, "b"), 0.0);
    assert_eq!(scalar(&s, "c"), 7.0, "untaken branch must not be evaluated");
    assert_eq!(scalar(&s, "d"), 2.0);
}

#[test]
fn inline_if_without_else_is_an_error() {
    let mut s = Scene::new();
    assert!(eval_script(&mut s, Dialect::Pipe, "a = 1 if 2 > 1").is_err());
}

#[test]
fn inline_if_selects_meshes() {
    let s = run("big = 1\np = box(2, 2, 2) if big == 1 else box(1, 1, 1)");
    assert!((volume(&s, "p") - 8.0).abs() < 1e-6);
}

#[test]
fn comparisons_and_booleans() {
    // Booleans stay booleans (like `x = true`); turn them into numbers to read back as scalars.
    let s = run("a = 1 if 1 < 2 < 3 else 0\nb = 1 if 1 < 3 < 2 else 0\nc = 1 if 2 >= 2 and not 1 == 2 else 0\nd = 1 if 0 or 5 != 5 else 0\ne = 1 if \"ac\" == \"ac\" else 0");
    assert_eq!(scalar(&s, "a"), 1.0);
    assert_eq!(scalar(&s, "b"), 0.0);
    assert_eq!(scalar(&s, "c"), 1.0);
    assert_eq!(scalar(&s, "d"), 0.0);
    assert_eq!(scalar(&s, "e"), 1.0);
}

#[test]
fn comprehension_nested_and_filtered() {
    let s = run(concat!(
        "nested = union([box(1, 1, 1, at=(i * 2, j * 2, 0)) for i in range(3) for j in range(2)])\n",
        "tri = union([box(1, 1, 1, at=(i * 2, j * 2, 0)) for i in range(3) for j in range(i)])\n",
        "odd = union([box(1, 1, 1, at=(i * 2, 0, 0)) for i in range(6) if i % 2 == 1])\n",
        "pts = [(0, 0), (2, 0), (4, 0)]\n",
        "pick = union([box(1, 1, 1, at=(pts[i][0], 0, 0)) for i in range(3) if i != 1])\n",
    ));
    assert!((volume(&s, "nested") - 6.0).abs() < 1e-6);
    assert!((volume(&s, "tri") - 3.0).abs() < 1e-6);
    assert!((volume(&s, "odd") - 3.0).abs() < 1e-6);
    assert!((volume(&s, "pick") - 2.0).abs() < 1e-6);
}

#[test]
fn plain_comprehension_and_tuple_unpack_unchanged() {
    let s = run("row = union([box(1, 1, 1, at=(i * 2, 0, 0)) for i in range(4)])\npair = union([box(1, 1, 1, at=(x, 0, z)) for (x, z) in [(0, 0), (3, 0)]])");
    assert!((volume(&s, "row") - 4.0).abs() < 1e-6);
    assert!((volume(&s, "pair") - 2.0).abs() < 1e-6);
}
