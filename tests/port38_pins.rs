//! PORT38 pins: the generated constructors in the
//! selector. The dataclass and attrs decorator readings,
//! the tuple and enum and TypedDict base readings, the
//! spelled __new__ reading, the effective constructor
//! through local bases, and the shaped count gated on the
//! refusal, proven over the library surface and
//! analyse_project, with the guard standings the grounding
//! states. Verdicts are read through the report dict in
//! the form PORT33-6 sets, never through the model's
//! fields, so a failure on the contract head is the
//! selector's standing and not a failure to compile. The
//! attrs pins stand at the library surface alone, in the
//! form PORT38-9 states.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use ostensible::analyse_project;
use ostensible::jsonvalue::JsonValue;
use ostensible::model::Analysis;
use ostensible::pyselect::{has_unselected_test_shapes, selectable_test_items};

static COUNTER: AtomicU32 = AtomicU32::new(0);

const CALC: &str = "def step(x):\n    return x + 1\n";

fn scratch(slug: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "ostensible-port38-{}-{n}-{slug}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("scratch directory stands");
    root
}

/// Stage a project of one paired source and one test file
/// carrying the given body, and return the project path.
fn pair_project(root: &Path, slug: &str, test_body: &str) -> PathBuf {
    let proj = root.join(slug);
    fs::create_dir_all(&proj).expect("project stands");
    fs::write(proj.join("calc.py"), CALC).expect("paired source writes");
    fs::write(proj.join("test_calc.py"), test_body).expect("test file writes");
    proj
}

/// The selectable items the selector names in one source,
/// at the library surface.
fn items(source: &str) -> Vec<String> {
    selectable_test_items(source, None).expect("the selector answers")
}

/// Whether the shaped count reads unselected test shapes
/// in one source beside the given items.
fn unselected(source: &str, items: &[String]) -> bool {
    has_unselected_test_shapes(source, items, None).expect("the count answers")
}

/// Read one file's verdict through the report dict, as
/// PORT33-6 charges. The pairs of the verdict object stand
/// returned, and the accessors below read them by key.
fn verdict_pairs(analysis: &Analysis, path: &str) -> Vec<(String, JsonValue)> {
    let JsonValue::Object(pairs) = analysis.to_dict() else {
        panic!("the report dict is an object");
    };
    for (key, value) in &pairs {
        if key != "verdicts" {
            continue;
        }
        let JsonValue::List(items) = value else {
            panic!("the verdicts stand as a list");
        };
        for item in items {
            let JsonValue::Object(fields) = item else {
                panic!("a verdict stands as an object");
            };
            let named = fields.iter().any(|(field, standing)| {
                field == "path" && matches!(standing, JsonValue::Str(text) if text == path)
            });
            if named {
                return fields.clone();
            }
        }
    }
    panic!("a verdict stands for {path}");
}

fn dict_str(pairs: &[(String, JsonValue)], key: &str) -> String {
    for (field, standing) in pairs {
        if field == key {
            if let JsonValue::Str(text) = standing {
                return text.clone();
            }
        }
    }
    panic!("the verdict carries {key} as a string");
}

fn dict_bool(pairs: &[(String, JsonValue)], key: &str) -> bool {
    for (field, standing) in pairs {
        if field == key {
            if let JsonValue::Bool(flag) = standing {
                return *flag;
            }
        }
    }
    panic!("the verdict carries {key} as a bool");
}

fn dict_str_list(pairs: &[(String, JsonValue)], key: &str) -> Vec<String> {
    for (field, standing) in pairs {
        if field == key {
            if let JsonValue::List(items) = standing {
                return items
                    .iter()
                    .map(|item| match item {
                        JsonValue::Str(text) => text.clone(),
                        _ => panic!("the list carries strings"),
                    })
                    .collect();
            }
        }
    }
    panic!("the verdict carries {key} as a list");
}

/// The verdict's functions as name and status pairs, read
/// through the dict in standing order.
fn dict_functions(pairs: &[(String, JsonValue)]) -> Vec<(String, String)> {
    for (field, standing) in pairs {
        if field == "functions" {
            if let JsonValue::List(items) = standing {
                return items
                    .iter()
                    .map(|item| {
                        let JsonValue::Object(fields) = item else {
                            panic!("a function verdict stands as an object");
                        };
                        (dict_str(fields, "name"), dict_str(fields, "status"))
                    })
                    .collect();
            }
        }
    }
    panic!("the verdict carries functions as a list");
}

#[test]
fn test_a_plain_dataclass_names_no_item() {
    let source = "from dataclasses import dataclass\n\n\n@dataclass\nclass TestData:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());

    let root = scratch("dataclass-door");
    let proj = pair_project(
        &root,
        "proj",
        "from dataclasses import dataclass\n\nfrom calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\n@dataclass\nclass TestData:\n    x: int\n\n    def test_value(self):\n        assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the dataclass file");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "no_tests"));
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(dict_str_list(&pairs, "test_functions"), ["test_step"]);
    assert_eq!(
        dict_functions(&pairs),
        [("test_step".to_string(), "can_fail".to_string())]
    );
}

#[test]
fn test_the_attribute_dataclass_spelling_names_no_item() {
    let source = "import dataclasses\n\n\n@dataclasses.dataclass\nclass TestData:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_frozen_dataclass_names_no_item() {
    let source = "from dataclasses import dataclass\n\n\n@dataclass(frozen=True)\nclass TestData:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_slots_dataclass_names_no_item() {
    let source = "from dataclasses import dataclass\n\n\n@dataclass(slots=True)\nclass TestData:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_the_eq_and_order_dataclass_spellings_name_no_item() {
    let source = "from dataclasses import dataclass\n\n\n@dataclass(eq=False)\nclass TestNoEq:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\n@dataclass(order=True)\nclass TestOrdered:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_fieldless_dataclass_names_no_item() {
    let source = "from dataclasses import dataclass\n\n\n@dataclass\nclass TestEmpty:\n    def test_value(self):\n        assert True\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_dataclass_on_a_plain_base_names_no_item() {
    let source = "from dataclasses import dataclass\n\n\nclass PlainBase:\n    pass\n\n\nclass InitBase:\n    def __init__(self):\n        self.x = 1\n\n\n@dataclass\nclass TestOnPlain(PlainBase):\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\n@dataclass\nclass TestOnInit(InitBase):\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_plain_class_inheriting_a_dataclass_names_no_item() {
    let source = "from dataclasses import dataclass\n\n\n@dataclass\nclass DataBase:\n    x: int\n\n    def test_base_value(self):\n        assert self.x == 1\n\n\nclass TestChild(DataBase):\n    def test_own_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_dataclass_grandchild_through_a_plain_middle_names_no_item() {
    let source = "from dataclasses import dataclass\n\n\n@dataclass\nclass DataRoot:\n    x: int\n\n    def test_root_value(self):\n        assert self.x == 1\n\n\nclass MiddlePlain(DataRoot):\n    pass\n\n\nclass TestGrand(MiddlePlain):\n    def test_grand_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_the_namedtuple_class_forms_name_no_item() {
    let source = "import typing\nfrom typing import NamedTuple\n\n\nclass TestBare(NamedTuple):\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\nclass TestAttribute(typing.NamedTuple):\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());

    let root = scratch("namedtuple-door");
    let proj = pair_project(
        &root,
        "proj",
        "from typing import NamedTuple\n\nfrom calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\nclass TestBare(NamedTuple):\n    x: int\n\n    def test_value(self):\n        assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the namedtuple file");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "no_tests"));
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(dict_str_list(&pairs, "test_functions"), ["test_step"]);
    assert_eq!(
        dict_functions(&pairs),
        [("test_step".to_string(), "can_fail".to_string())]
    );
}

#[test]
fn test_a_class_deriving_from_a_name_bound_to_a_namedtuple_call_names_no_item() {
    let source = "from typing import NamedTuple\n\n\nBase = NamedTuple(\"Base\", [(\"x\", int)])\n\n\nclass TestDerived(Base):\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_class_deriving_from_a_tuple_call_base_names_no_item() {
    let source = "import collections\nimport typing\n\n\nclass TestFromNamedtupleCall(collections.namedtuple(\"Point\", [\"x\"])):\n    def test_value(self):\n        assert self.x == 1\n\n\nclass TestFromNamedTupleCall(typing.NamedTuple(\"Pair\", [(\"x\", int)])):\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_the_enum_spellings_name_no_item() {
    let source = "from enum import Enum, IntEnum, StrEnum\n\n\nclass TestChoices(Enum):\n    A = 1\n\n    def test_value(self):\n        assert self.A.value == 1\n\n\nclass TestNumbers(IntEnum):\n    A = 1\n\n    def test_value(self):\n        assert self.A == 1\n\n\nclass TestWords(StrEnum):\n    A = \"a\"\n\n    def test_value(self):\n        assert self.A == \"a\"\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_the_typeddict_spellings_name_no_item() {
    let source = "import typing\nfrom typing import TypedDict\n\n\nclass TestBareShape(TypedDict):\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\nclass TestAttributeShape(typing.TypedDict):\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_the_attrs_define_spelling_names_no_item() {
    let source = "import attrs\n\n\n@attrs.define\nclass TestDefined:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_the_remaining_attrs_spellings_name_no_item() {
    let source = "import attr\nimport attrs\n\n\n@attrs.frozen\nclass TestFrozen:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\n@attrs.mutable\nclass TestMutable:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\n@attr.s\nclass TestClassicS:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\n@attr.attrs\nclass TestClassicAttrs:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_class_spelling_a_new_of_its_own_names_no_item() {
    let source = "class TestSpelledNew:\n    def __new__(cls):\n        return super().__new__(cls)\n\n    def test_value(self):\n        assert True\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_class_inheriting_a_spelled_init_names_no_item() {
    let source = "class InitBase:\n    def __init__(self):\n        self.x = 1\n\n\nclass TestInheritsInit(InitBase):\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_class_inheriting_a_spelled_new_names_no_item() {
    let source = "class NewBase:\n    def __new__(cls):\n        return super().__new__(cls)\n\n\nclass TestInheritsNew(NewBase):\n    def test_value(self):\n        assert True\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_dataclass_under_a_deselected_name_counts_no_shape() {
    let source = "from dataclasses import dataclass\n\n\ndef test_live():\n    assert True\n\n\n@dataclass\nclass DataShape:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    let named = items(source);
    assert_eq!(named, ["test_live"]);
    assert!(!unselected(source, &named));

    let root = scratch("deselected-door");
    let proj = pair_project(
        &root,
        "proj",
        "from dataclasses import dataclass\n\nfrom calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\n@dataclass\nclass DataShape:\n    x: int\n\n    def test_value(self):\n        assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the deselected dataclass file");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "no_tests"));
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(dict_str_list(&pairs, "test_functions"), ["test_step"]);
}

#[test]
fn test_a_dataclass_with_init_set_to_false_stands_collected() {
    let source = "from dataclasses import dataclass\n\n\n@dataclass(init=False)\nclass TestNoInit:\n    x: int = 0\n\n    def test_value(self):\n        assert self.x == 0\n";
    assert_eq!(items(source), ["TestNoInit::test_value"]);
}

#[test]
fn test_an_attrs_define_with_init_set_to_false_stands_named() {
    let source = "import attrs\n\n\n@attrs.define(init=False)\nclass TestAttrsNoInit:\n    x: int = 0\n\n    def test_value(self):\n        assert self.x == 0\n";
    assert_eq!(items(source), ["TestAttrsNoInit::test_value"]);
}

#[test]
fn test_a_namedtuple_subclass_spelling_an_init_stands_refused() {
    let source = "from typing import NamedTuple\n\n\nclass TestTupleInit(NamedTuple):\n    x: int\n\n    def __init__(self, x):\n        self._x = x\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_dataclass_spelling_an_init_of_its_own_stands_refused() {
    let source = "from dataclasses import dataclass\n\n\n@dataclass\nclass TestOwnInit:\n    x: int\n\n    def __init__(self, x):\n        self.x = x\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_plain_class_stands_collected_whole() {
    let source = "class TestPlain:\n    def test_value(self):\n        assert True\n";
    assert_eq!(items(source), ["TestPlain::test_value"]);
}

#[test]
fn test_testcase_subclasses_spelling_either_constructor_stand_collected() {
    let source = "import unittest\n\n\nclass TestCaseInit(unittest.TestCase):\n    def __init__(self, method_name=\"runTest\"):\n        super().__init__(method_name)\n\n    def test_value(self):\n        assert True\n\n\nclass TestCaseNew(unittest.TestCase):\n    def __new__(cls, *args, **kwargs):\n        return super().__new__(cls)\n\n    def test_value(self):\n        assert True\n";
    assert_eq!(
        items(source),
        ["TestCaseInit::test_value", "TestCaseNew::test_value"]
    );
}

#[test]
fn test_a_bare_functional_tuple_assignment_names_nothing() {
    let source = "from typing import NamedTuple\n\n\nTestShape = NamedTuple(\"TestShape\", [(\"x\", int)])\n";
    assert_eq!(items(source), Vec::<String>::new());
}

#[test]
fn test_a_dataclass_decorator_spelled_under_an_alias_stands_named() {
    let source = "from dataclasses import dataclass as dc\n\n\n@dc\nclass TestAliased:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), ["TestAliased::test_value"]);
}

#[test]
fn test_a_named_dataclass_beside_a_live_function_counts_no_shape() {
    let source = "from dataclasses import dataclass\n\n\ndef test_live():\n    assert True\n\n\n@dataclass\nclass TestData:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    let named = items(source);
    assert!(named.contains(&"test_live".to_string()));
    assert!(!unselected(source, &named));
}

#[test]
fn test_a_testcase_class_spelling_an_init_counts_its_unselected_shapes() {
    let source = "import unittest\n\n\nclass TestSpelled(unittest.TestCase):\n    def __init__(self, method_name=\"runTest\"):\n        super().__init__(method_name)\n\n    def test_selected(self):\n        assert True\n\n\nclass Helper:\n    def test_hidden(self):\n        assert True\n";
    let named = items(source);
    assert_eq!(named, ["TestSpelled::test_selected"]);
    assert!(unselected(source, &named));
}

#[test]
fn test_the_init_exception_reads_the_constant_false_alone() {
    let source = "from dataclasses import dataclass\nfrom attrs import define\n\nFLAG = False\n\n\n@dataclass(init=0)\nclass TestZero:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\n@dataclass(init=None)\nclass TestNone:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\n@dataclass(init=FLAG)\nclass TestNamed:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n\n\n@define(init=0)\nclass TestAttrsZero:\n    x: int\n\n    def test_value(self):\n        assert self.x == 1\n";
    assert_eq!(items(source), Vec::<String>::new());
}
