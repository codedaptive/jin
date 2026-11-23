use super::shape_word::shape_word;
use checks::Shape;

#[test]
fn shape_word_names_each_shape() {
    for (shape, expected) in [(Shape::CargoWorkspace, "cargo workspace"), (Shape::Pytest, "pytest")] {
        assert_eq!(shape_word(shape), expected, "{shape:?}");
    }
}
