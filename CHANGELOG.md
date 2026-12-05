# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Full rectilinear polygon decomposition algorithms in `rpolygon_cut` (`rpolygon_cut_convex`, `rpolygon_cut_explicit`, `rpolygon_cut_implicit`, `rpolygon_cut_rectangle`) ported from the C++ implementation, plus the `rpolygon_cut_convex_full` full-vertex baseline
- `is_canonical`, `canonicalize`, and `rpolygon_expand` for the even-index representation, and `RPolygon::is_canonical`
- `RPolygon` vertex iterator (`iter` / `IntoIterator`)
- `recti` module mirroring the C++ top-level header: `Rectangle::from_intervals`, `ll`, `ur`, `HSegment`, `VSegment`, and re-exported generic helpers
- Generic free functions `overlap`, `contain`, `intersection`, `min_dist`, `min_dist_change`, `nearest`, `measure_of`, `center`, `lower`, `upper`, `my_abs`
- `Interval` `measure`, `get_center`, `lower_corner`, `upper_corner`, `nearest_to`
- `Point` `rotates`, `inv_rotates`, `nearest_to`, component-wise `get_center` / `lower_corner` / `upper_corner` / `measure`
- `ManhattanArc` `get_center` and `get_lower_corner`
- Generic 2D/3D global router (`IntPoint` trait, `Point3D`) with `to_svg_3d` / `save_svg_3d`
- `DMEAlgorithm::total_wirelength`, `dme_algorithm::example_dme_usage`, `dme_visualizer::visualize_example_tree`, and `create_interactive_svg`
- Steiner forest grid module (`steiner_forest_grid`) matching C++/Python
- Cross-language verification tests (11 integration tests)
- Polygon `signed_area_x2` and RPolygon `signed_area` benchmarks
- Cross-links to polyglot implementations (physdes-cpp, physdes-py)
- SVG document comments (`svgbobdoc`) for `cargo doc`
- const-fn support for core types
- quickcheck property-based tests

### Changed

- `rpolygon_make_monotone_hull` / `rpolygon_make_convex_hull` now follow the C++ linked-list algorithm (previous implementation used a naive concavity sweep / Andrew hull)
- `GlobalRouter::new` terminal sort: added deterministic tiebreaker
- Sync with sibling C++/Python projects — all three now produce identical numerical results
- Sync with sibling C++ project (physdes-cpp) by opencode + deepseek-v4-flash
- `GlobalRoutingTree` insertion search prunes subtrees via per-node bounding boxes (output-preserving; ~3.8x faster at 2000 terminals)
- `steiner_forest_grid` caches component roots once per iteration instead of calling `find` per edge (output-preserving)

### Fixed

- Various clippy warnings
