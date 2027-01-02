//! The selector of PORT7-9, selectable_test_items and
//! has_unselected_test_shapes, reproducing the collection
//! rules the landed Python states: the unittest bindings of
//! the module body, the TestCase resolution through local
//! bases, the fixture readings, and the shaped count.

use crate::pyast::*;
use crate::pyscan::parse_for_select;
use crate::pyscan::{
    function_name_matches, is_fixture_definition, module_has_fixture_class, ScanRefusal,
};
use crate::settings::{name_matches, CollectionSettings};
use std::collections::{HashMap, HashSet};

fn is_funcdef(node: &Stmt) -> bool {
    matches!(node.kind, StmtKind::FuncDef { .. })
}

fn is_classdef(node: &Stmt) -> bool {
    matches!(node.kind, StmtKind::ClassDef { .. })
}

fn def_name(node: &Stmt) -> &str {
    match &node.kind {
        StmtKind::FuncDef { name, .. } => name,
        StmtKind::ClassDef { name, .. } => name,
        _ => unreachable!(),
    }
}

fn def_body(node: &Stmt) -> &[Stmt] {
    match &node.kind {
        StmtKind::FuncDef { body, .. } => body,
        StmtKind::ClassDef { body, .. } => body,
        _ => unreachable!(),
    }
}

fn def_decorators(node: &Stmt) -> &[Expr] {
    match &node.kind {
        StmtKind::FuncDef { decorators, .. } => decorators,
        StmtKind::ClassDef { decorators, .. } => decorators,
        _ => unreachable!(),
    }
}

fn class_bases(node: &Stmt) -> &[Expr] {
    match &node.kind {
        StmtKind::ClassDef { bases, .. } => bases,
        _ => &[],
    }
}

/// The names in this module that refer to unittest and its
/// TestCase, read from the module body's own import
/// statements alone.
fn unittest_bindings(module: &Module) -> (HashSet<String>, HashSet<String>) {
    let mut testcase_names: HashSet<String> = HashSet::new();
    let mut module_names: HashSet<String> = HashSet::new();
    for node in &module.body {
        match &node.kind {
            StmtKind::Import { names } => {
                for alias in names {
                    if alias.name == "unittest" {
                        module_names.insert(
                            alias
                                .asname
                                .clone()
                                .unwrap_or_else(|| "unittest".to_string()),
                        );
                    }
                }
            }
            StmtKind::ImportFrom { module, names, .. } => {
                if matches!(module.as_deref(), Some("unittest") | Some("unittest.case")) {
                    for alias in names {
                        if alias.name == "TestCase" {
                            testcase_names.insert(
                                alias
                                    .asname
                                    .clone()
                                    .unwrap_or_else(|| "TestCase".to_string()),
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
    (testcase_names, module_names)
}

/// The selector chain standing of the interpreter,
/// measured against the landed Python at the default
/// recursion limit and stated in the amendment to PORT7-7
/// in CONTRACT.md. The TestCase resolution and the
/// inherited method reading each stand to a chain of 996
/// classes and refuse at 997.
const SELECTOR_CHAIN_STANDING: usize = 997;

/// The depth the interpreter's TestCase resolution reaches
/// from one class, in call frames counting the class's own
/// frame as one, with the resolution's short circuit and
/// cycle guard read as the Python reads them. The second
/// value states whether the resolution found a TestCase.
fn testcase_reach(
    node: &Stmt,
    classes: &HashMap<String, &Stmt>,
    bindings: &(HashSet<String>, HashSet<String>),
    seen: &HashSet<usize>,
) -> (usize, bool) {
    if seen.contains(&node.id) {
        return (1, false);
    }
    let mut seen = seen.clone();
    seen.insert(node.id);
    let (testcase_names, module_names) = bindings;
    let mut deepest = 1usize;
    for base in class_bases(node) {
        match &base.kind {
            ExprKind::Name(name) => {
                if testcase_names.contains(name) {
                    return (deepest, true);
                }
                if let Some(local) = classes.get(name) {
                    let (sub, resolved) = testcase_reach(local, classes, bindings, &seen);
                    deepest = deepest.max(1 + sub);
                    if resolved {
                        return (deepest, true);
                    }
                }
            }
            ExprKind::Attribute { value, attr }
                if attr == "TestCase"
                    && matches!(&value.kind, ExprKind::Name(name) if module_names.contains(name)) =>
            {
                return (deepest, true);
            }
            _ => {}
        }
    }
    (deepest, false)
}

/// The depth the interpreter's inherited method reading
/// reaches from one class, in call frames counting the
/// class's own frame as one, following every local base
/// with the cycle guard the Python states.
fn method_path(node: &Stmt, classes: &HashMap<String, &Stmt>, seen: &HashSet<usize>) -> usize {
    if seen.contains(&node.id) {
        return 1;
    }
    let mut seen = seen.clone();
    seen.insert(node.id);
    let mut deepest = 1usize;
    for base in class_bases(node) {
        if let ExprKind::Name(name) = &base.kind {
            if let Some(local) = classes.get(name) {
                deepest = deepest.max(1 + method_path(local, classes, &seen));
            }
        }
    }
    deepest
}

/// Refuse when the selector's own recursions over one
/// module would pass the chain standing, the check the
/// selector makes before it reads any class.
fn selector_chain_guard(
    classes: &HashMap<String, &Stmt>,
    bindings: &(HashSet<String>, HashSet<String>),
    tuple_bindings: &HashMap<String, bool>,
    settings: &CollectionSettings,
) -> Result<(), ScanRefusal> {
    for node in classes.values() {
        if is_fixture_definition(def_decorators(node)) || sets_test_false(node) {
            continue;
        }
        let (reach, _) = testcase_reach(node, classes, bindings, &HashSet::new());
        if reach >= SELECTOR_CHAIN_STANDING {
            return Err(crate::pyscan::recursion_refusal());
        }
        if class_yields_methods(node, classes, bindings, tuple_bindings, settings)
            && method_path(node, classes, &HashSet::new()) >= SELECTOR_CHAIN_STANDING
        {
            return Err(crate::pyscan::recursion_refusal());
        }
    }
    Ok(())
}

/// Whether a class resolves to a unittest TestCase through
/// the names the module itself binds, recursively through
/// local classes with a cycle guard.
fn is_testcase_class(
    node: &Stmt,
    classes: &HashMap<String, &Stmt>,
    bindings: &(HashSet<String>, HashSet<String>),
    seen: &HashSet<usize>,
) -> bool {
    if seen.contains(&node.id) {
        return false;
    }
    let mut seen = seen.clone();
    seen.insert(node.id);
    let (testcase_names, module_names) = bindings;
    for base in class_bases(node) {
        match &base.kind {
            ExprKind::Name(name) => {
                if testcase_names.contains(name) {
                    return true;
                }
                if let Some(local) = classes.get(name) {
                    if is_testcase_class(local, classes, bindings, &seen) {
                        return true;
                    }
                }
            }
            ExprKind::Attribute { value, attr }
                if attr == "TestCase"
                    && matches!(&value.kind, ExprKind::Name(name) if module_names.contains(name)) =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

/// Whether a class body assigns the constant False to
/// __test__.
fn sets_test_false(node: &Stmt) -> bool {
    for member in def_body(node) {
        if let StmtKind::Assign { targets, value } = &member.kind {
            if let ExprKind::Constant(ConstVal::Bool(false)) = &value.kind {
                for target in targets {
                    if matches!(&target.kind, ExprKind::Name(name) if name == "__test__") {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Whether a class body assigns the constant True to
/// __test__.
fn sets_test_true(node: &Stmt) -> bool {
    for member in def_body(node) {
        if let StmtKind::Assign { targets, value } = &member.kind {
            if let ExprKind::Constant(ConstVal::Bool(true)) = &value.kind {
                for target in targets {
                    if matches!(&target.kind, ExprKind::Name(name) if name == "__test__") {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// The constant boolean an expression spells, where it
/// spells one.
fn bool_constant(expr: &Expr) -> Option<bool> {
    match &expr.kind {
        ExprKind::Constant(ConstVal::Bool(value)) => Some(*value),
        _ => None,
    }
}

/// The __test__ standings of PORT35 read over one module.
/// The module field states the module standing of
/// PORT35-1. The withheld definitions hold the statement
/// identifiers of the function and class definitions the
/// standings of PORT35-2 and PORT35-4 withhold, and the
/// withheld methods hold the statement identifiers of the
/// method definitions PORT35-4 withholds from outside a
/// class body. The restored definitions hold the statement
/// identifiers of the class definitions a later assignment
/// of the constant True stands on from outside a class
/// body, the standing the amendment to PORT35-4 reads
/// between a class and a deselected base.
struct TestStandings {
    module: bool,
    withheld_defs: HashSet<usize>,
    withheld_methods: HashSet<usize>,
    restored_defs: HashSet<usize>,
}

/// Read the module body's __test__ assignments in source
/// order, in the standing manner of the module readings.
/// An assignment lands on the definition its name stands
/// for where the assignment stands, a later assignment of
/// the constant True to the same attribute restores what
/// an assignment of the constant False withheld, and a
/// redefinition of a name stands clear of every assignment
/// that landed on the definition it replaces, the new
/// definition's own identifier standing in no set. The
/// bare name assignment follows the same discipline under
/// the amendment to PORT35-1, the module standing standing
/// as the value the last assignment on the name leaves.
/// An assignment on a name the body does not define stands
/// unread, and an assignment standing under a conditional
/// or carrying an annotation never reaches this reading,
/// the walk reading the body's direct statements alone.
fn test_standings(tree: &Module, classes: &HashMap<String, &Stmt>) -> TestStandings {
    let mut standings = TestStandings {
        module: false,
        withheld_defs: HashSet::new(),
        withheld_methods: HashSet::new(),
        restored_defs: HashSet::new(),
    };
    // The binding a module level name stands for where the
    // walk stands, the flag stating whether the binding is
    // a class.
    let mut bindings: HashMap<String, (bool, &Stmt)> = HashMap::new();
    for node in &tree.body {
        match &node.kind {
            StmtKind::FuncDef { name, .. } => {
                bindings.insert(name.clone(), (false, node));
            }
            StmtKind::ClassDef { name, .. } => {
                bindings.insert(name.clone(), (true, node));
            }
            StmtKind::Assign { targets, value } => {
                let Some(flag) = bool_constant(value) else {
                    continue;
                };
                for target in targets {
                    match &target.kind {
                        ExprKind::Name(name) if name == "__test__" => {
                            standings.module = !flag;
                        }
                        ExprKind::Attribute { value: inner, attr } if attr == "__test__" => {
                            match &inner.kind {
                                ExprKind::Name(name) => {
                                    if let Some((is_class, def)) = bindings.get(name) {
                                        if flag {
                                            standings.withheld_defs.remove(&def.id);
                                            if *is_class {
                                                standings.restored_defs.insert(def.id);
                                            }
                                        } else {
                                            standings.withheld_defs.insert(def.id);
                                            if *is_class {
                                                standings.restored_defs.remove(&def.id);
                                            }
                                        }
                                    }
                                }
                                ExprKind::Attribute {
                                    value: base,
                                    attr: method,
                                } => {
                                    if let ExprKind::Name(class_name) = &base.kind {
                                        if let Some((true, def)) = bindings.get(class_name) {
                                            let nodes =
                                                test_method_nodes(def, classes, &HashSet::new());
                                            if let Some((_, method_def)) =
                                                nodes.iter().find(|(held, _)| held == method)
                                            {
                                                if flag {
                                                    standings
                                                        .withheld_methods
                                                        .remove(&method_def.id);
                                                } else {
                                                    standings
                                                        .withheld_methods
                                                        .insert(method_def.id);
                                                }
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    standings
}

/// The method definitions one class body withholds under
/// PORT35-3, read in the body's own source order on the
/// discipline of PORT35-2. An assignment lands on the
/// method definition its name stands for in the body where
/// the assignment stands, so an assignment on a name the
/// body does not define, the shape of an inherited method
/// named in a subclass body, stands unread.
fn body_withheld_methods(body: &[Stmt]) -> HashSet<usize> {
    let mut current: HashMap<String, &Stmt> = HashMap::new();
    let mut withheld: HashSet<usize> = HashSet::new();
    for member in body {
        match &member.kind {
            StmtKind::FuncDef { name, .. } => {
                current.insert(name.clone(), member);
            }
            StmtKind::Assign { targets, value } => {
                let Some(flag) = bool_constant(value) else {
                    continue;
                };
                for target in targets {
                    if let ExprKind::Attribute { value: inner, attr } = &target.kind {
                        if attr == "__test__" {
                            if let ExprKind::Name(name) = &inner.kind {
                                if let Some(def) = current.get(name) {
                                    if flag {
                                        withheld.remove(&def.id);
                                    } else {
                                        withheld.insert(def.id);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    withheld
}

/// The method definitions every class body in the module
/// withholds under PORT35-3, gathered over the walk the
/// shaped count reads. A definition stands in exactly one
/// body, so the union over bodies reads each definition's
/// own standing exactly.
fn all_body_withheld_methods(tree: &Module) -> HashSet<usize> {
    let mut withheld: HashSet<usize> = HashSet::new();
    for node in crate::pywalk::walk(tree) {
        let Some(stmt) = node.as_stmt() else { continue };
        if is_classdef(stmt) {
            withheld.extend(body_withheld_methods(def_body(stmt)));
        }
    }
    withheld
}

/// The standing one class's own statements leave on the
/// __test__ name, where they leave one, read under the
/// amendment to PORT35-4. An assignment of the constant
/// False standing on the class's name from outside its
/// body withholds the class. An assignment of the
/// constant True standing on the class's name from
/// outside its body restores the class, and the restore
/// outranks the class body's own assignment of the
/// constant False, as the attribute on the class object
/// ends at the value the later assignment leaves. The
/// class body's own assignment of the constant False
/// withholds the class beside those standings, as
/// PORT7-9 reads it, and its own assignment of the
/// constant True leaves it standing. A class whose
/// statements leave no standing on the name reads as
/// neither.
fn own_test_standing(node: &Stmt, standings: &TestStandings) -> Option<bool> {
    if standings.withheld_defs.contains(&node.id) {
        return Some(false);
    }
    if standings.restored_defs.contains(&node.id) {
        return Some(true);
    }
    if sets_test_false(node) {
        return Some(false);
    }
    if sets_test_true(node) {
        return Some(true);
    }
    None
}

/// The standing a class takes from the bases it names,
/// following the inheritance in the order the effective
/// method reading follows it, the nearest standing the
/// walk meets carrying the class. A base whose own
/// ancestry leaves it no standing passes the walk to the
/// next base, and a cycle in the bases leaves the class
/// with no standing from the walk.
fn inherited_test_standing(
    node: &Stmt,
    classes: &HashMap<String, &Stmt>,
    standings: &TestStandings,
    seen: &HashSet<usize>,
) -> Option<bool> {
    let mut seen = seen.clone();
    seen.insert(node.id);
    for base in class_bases(node) {
        if let ExprKind::Name(name) = &base.kind {
            if let Some(local) = classes.get(name) {
                if seen.contains(&local.id) {
                    continue;
                }
                if let Some(standing) = own_test_standing(local, standings) {
                    return Some(standing);
                }
                if let Some(standing) = inherited_test_standing(local, classes, standings, &seen) {
                    return Some(standing);
                }
            }
        }
    }
    None
}

/// Whether a class's effective __test__ standing is the
/// constant False, read as the arbiter reads the
/// attribute on the class object under the amendment to
/// PORT35-4. The class's own standing carries it where
/// the class leaves one, and the standing a base carries
/// reaches it where it leaves none. The items reading
/// and the shaped count read this one withholding, so a
/// class the standing withholds yields no methods and
/// counts no shapes.
fn class_test_withheld(
    node: &Stmt,
    classes: &HashMap<String, &Stmt>,
    standings: &TestStandings,
) -> bool {
    if let Some(standing) = own_test_standing(node, standings) {
        return !standing;
    }
    inherited_test_standing(node, classes, standings, &HashSet::new()) == Some(false)
}

/// Whether a class defines an __init__ of its own.
fn defines_init(node: &Stmt) -> bool {
    def_body(node)
        .iter()
        .any(|member| is_funcdef(member) && def_name(member) == "__init__")
}

/// Whether a class defines a __new__ of its own, the
/// second constructor name of PORT38-6.
fn defines_new(node: &Stmt) -> bool {
    def_body(node)
        .iter()
        .any(|member| is_funcdef(member) && def_name(member) == "__new__")
}

/// The expression a decorator names, with one call layer
/// unwrapped in the standing manner of the decorator
/// readings.
fn decorator_target(decorator: &Expr) -> &Expr {
    match &decorator.kind {
        ExprKind::Call { func, .. } => func.as_ref(),
        _ => decorator,
    }
}

/// Whether a decorator stands called with the keyword
/// init set to the constant False, the exception of
/// PORT38-1 and PORT38-2. The wider falsy constants stand
/// outside the exception, as PORT38-8 states.
fn decorator_init_false(decorator: &Expr) -> bool {
    match &decorator.kind {
        ExprKind::Call { keywords, .. } => keywords.iter().any(|keyword| {
            keyword.arg.as_deref() == Some("init")
                && matches!(
                    &keyword.value.kind,
                    ExprKind::Constant(ConstVal::Bool(false))
                )
        }),
        _ => false,
    }
}

/// Whether an expression stands as the bare name given.
fn is_bare_name(expr: &Expr, name: &str) -> bool {
    matches!(&expr.kind, ExprKind::Name(held) if held == name)
}

/// Whether an expression stands as the given attribute
/// of the given bare name.
fn is_attribute_of(expr: &Expr, module: &str, attr: &str) -> bool {
    matches!(&expr.kind, ExprKind::Attribute { value, attr: held }
        if held == attr && is_bare_name(value, module))
}

/// Whether a class carries the dataclass decorator of
/// PORT38-1 in a spelling that generates a constructor,
/// the bare name dataclass or the attribute dataclass of
/// the bare name dataclasses, bare or called, saving the
/// call whose init keyword carries the constant False.
fn generates_dataclass_init(node: &Stmt) -> bool {
    def_decorators(node).iter().any(|decorator| {
        let target = decorator_target(decorator);
        (is_bare_name(target, "dataclass") || is_attribute_of(target, "dataclasses", "dataclass"))
            && !decorator_init_false(decorator)
    })
}

/// Whether a class carries an attrs decorator of
/// PORT38-2 in a spelling that generates a constructor,
/// the attribute define or frozen or mutable of the bare
/// name attrs, the attribute s or attrs of the bare name
/// attr, or the bare name define or frozen or mutable,
/// bare or called, saving the call whose init keyword
/// carries the constant False. The bare names attrs and
/// s standing alone name no machinery and stand outside
/// the reading, as PORT38-8 states.
fn generates_attrs_init(node: &Stmt) -> bool {
    def_decorators(node).iter().any(|decorator| {
        let target = decorator_target(decorator);
        let spelled = match &target.kind {
            ExprKind::Name(name) => matches!(name.as_str(), "define" | "frozen" | "mutable"),
            ExprKind::Attribute { value, attr } => {
                (is_bare_name(value, "attrs")
                    && matches!(attr.as_str(), "define" | "frozen" | "mutable"))
                    || (is_bare_name(value, "attr") && matches!(attr.as_str(), "s" | "attrs"))
            }
            _ => false,
        };
        spelled && !decorator_init_false(decorator)
    })
}

/// Whether an expression is one of the four spellings
/// whose call generates a tuple class, the bare name
/// NamedTuple or namedtuple or the attribute NamedTuple
/// of the bare name typing or the attribute namedtuple
/// of the bare name collections, the call spellings of
/// PORT38-3.
fn is_tuple_call_spelling(func: &Expr) -> bool {
    is_bare_name(func, "NamedTuple")
        || is_bare_name(func, "namedtuple")
        || is_attribute_of(func, "typing", "NamedTuple")
        || is_attribute_of(func, "collections", "namedtuple")
}

/// The module body's bindings of names to calls of the
/// tuple spellings, the third seat of PORT38-3, read in
/// source order in the standing manner of the module
/// readings. A name stands at the standing its last
/// binding in the body leaves, a definition of the name
/// or an assignment of any other value standing as a
/// binding that is no tuple call.
fn tuple_bindings(tree: &Module) -> HashMap<String, bool> {
    let mut bindings: HashMap<String, bool> = HashMap::new();
    for node in &tree.body {
        match &node.kind {
            StmtKind::Assign { targets, value } => {
                let is_call = matches!(&value.kind, ExprKind::Call { func, .. } if is_tuple_call_spelling(func));
                for target in targets {
                    if let ExprKind::Name(name) = &target.kind {
                        bindings.insert(name.clone(), is_call);
                    }
                }
            }
            StmtKind::ClassDef { name, .. } | StmtKind::FuncDef { name, .. } => {
                bindings.insert(name.clone(), false);
            }
            _ => {}
        }
    }
    bindings
}

/// Whether a class's bases carry a tuple spelling of
/// PORT38-3 in any of its three seats, the bare name or
/// the typing attribute standing as a base, a call of
/// one of the four spellings standing as a base, or a
/// name the module body binds to such a call standing
/// as a base.
fn tuple_base_refused(node: &Stmt, bindings: &HashMap<String, bool>) -> bool {
    class_bases(node).iter().any(|base| match &base.kind {
        ExprKind::Name(name) => {
            name == "NamedTuple" || bindings.get(name).copied().unwrap_or(false)
        }
        ExprKind::Attribute { .. } => is_attribute_of(base, "typing", "NamedTuple"),
        ExprKind::Call { func, .. } => is_tuple_call_spelling(func),
        _ => false,
    })
}

/// Whether a class's bases carry an enum spelling of
/// PORT38-4, the bare name Enum or IntEnum or StrEnum or
/// the attribute of the bare name enum. The bases Flag
/// and IntFlag stand unprobed and outside the reading,
/// as PORT38-8 states.
fn enum_base_refused(node: &Stmt) -> bool {
    class_bases(node).iter().any(|base| match &base.kind {
        ExprKind::Name(name) => matches!(name.as_str(), "Enum" | "IntEnum" | "StrEnum"),
        ExprKind::Attribute { .. } => ["Enum", "IntEnum", "StrEnum"]
            .iter()
            .any(|attr| is_attribute_of(base, "enum", attr)),
        _ => false,
    })
}

/// Whether a class's bases carry the TypedDict spelling
/// of PORT38-5, the bare name or the attribute of the
/// bare name typing.
fn typeddict_base_refused(node: &Stmt) -> bool {
    class_bases(node)
        .iter()
        .any(|base| is_bare_name(base, "TypedDict") || is_attribute_of(base, "typing", "TypedDict"))
}

/// Whether a class carries a refused constructor
/// standing of its own, spelled in its body under either
/// constructor name or generated onto it under
/// PORT38-1 to PORT38-5.
fn own_constructor_refused(node: &Stmt, bindings: &HashMap<String, bool>) -> bool {
    defines_init(node)
        || defines_new(node)
        || generates_dataclass_init(node)
        || generates_attrs_init(node)
        || tuple_base_refused(node, bindings)
        || enum_base_refused(node)
        || typeddict_base_refused(node)
}

/// Whether a class's effective constructor stands
/// refused under PORT38-6, its own standing read first
/// and a local base's standing reaching it at any depth
/// of the local chain, following local bases by name in
/// base order with the cycle guard of the effective
/// method reading. A base standing as no local class
/// name stands unresolved under this reading, saving a
/// base a reading of this section reads at the base
/// itself.
fn effective_constructor_refused(
    node: &Stmt,
    classes: &HashMap<String, &Stmt>,
    bindings: &HashMap<String, bool>,
    seen: &HashSet<usize>,
) -> bool {
    if own_constructor_refused(node, bindings) {
        return true;
    }
    if seen.contains(&node.id) {
        return false;
    }
    let mut seen = seen.clone();
    seen.insert(node.id);
    for base in class_bases(node) {
        if let ExprKind::Name(name) = &base.kind {
            if let Some(local) = classes.get(name) {
                if effective_constructor_refused(local, classes, bindings, &seen) {
                    return true;
                }
            }
        }
    }
    false
}

/// Whether a class stands refused on its effective
/// constructor, the gate PORT38-8 seats beside the
/// spelled init reading.
fn constructor_refused(
    node: &Stmt,
    classes: &HashMap<String, &Stmt>,
    bindings: &HashMap<String, bool>,
) -> bool {
    effective_constructor_refused(node, classes, bindings, &HashSet::new())
}

/// Whether the selector names methods of this class.
fn class_yields_methods(
    node: &Stmt,
    classes: &HashMap<String, &Stmt>,
    bindings: &(HashSet<String>, HashSet<String>),
    tuple_bindings: &HashMap<String, bool>,
    settings: &CollectionSettings,
) -> bool {
    if is_fixture_definition(def_decorators(node)) {
        return false;
    }
    if sets_test_false(node) {
        return false;
    }
    if is_testcase_class(node, classes, bindings, &HashSet::new()) {
        return true;
    }
    if constructor_refused(node, classes, tuple_bindings) {
        return false;
    }
    match &settings.python_classes {
        Some(patterns) => name_matches(def_name(node), patterns),
        None => def_name(node).starts_with("Test"),
    }
}

/// The effective method definitions of a class, by name, in
/// the order the class body first gives them with inherited
/// names in base order after. Insertion follows the first
/// standing of a name and the last definition wins for it,
/// as the Python's map reads.
fn test_method_nodes<'a>(
    node: &'a Stmt,
    classes: &HashMap<String, &'a Stmt>,
    seen: &HashSet<usize>,
) -> Vec<(String, &'a Stmt)> {
    let mut nodes: Vec<(String, &Stmt)> = Vec::new();
    for member in def_body(node) {
        if is_funcdef(member) {
            let name = def_name(member).to_string();
            if let Some(entry) = nodes.iter_mut().find(|(held, _)| *held == name) {
                entry.1 = member;
            } else {
                nodes.push((name, member));
            }
        }
    }
    if seen.contains(&node.id) {
        return nodes;
    }
    let mut seen = seen.clone();
    seen.insert(node.id);
    for base in class_bases(node) {
        if let ExprKind::Name(name) = &base.kind {
            if let Some(local) = classes.get(name) {
                for (name, member) in test_method_nodes(local, classes, &seen) {
                    if !nodes.iter().any(|(held, _)| *held == name) {
                        nodes.push((name, member));
                    }
                }
            }
        }
    }
    nodes
}

/// Test method names of a class, its own first, then
/// inherited, the fixture exclusion read on the effective
/// definition where it holds.
fn test_method_names(
    node: &Stmt,
    classes: &HashMap<String, &Stmt>,
    settings: &CollectionSettings,
    exclude_fixtures: bool,
) -> Vec<String> {
    let mut names = Vec::new();
    for (name, member) in test_method_nodes(node, classes, &HashSet::new()) {
        if !function_name_matches(&name, settings) {
            continue;
        }
        if exclude_fixtures && is_fixture_definition(def_decorators(member)) {
            continue;
        }
        names.push(name);
    }
    names
}

fn default_settings() -> CollectionSettings {
    CollectionSettings {
        python_functions: None,
        python_classes: None,
        python_files: None,
    }
}

/// Return the selectable test items of a file in source
/// order.
pub fn selectable_test_items(
    source: &str,
    settings: Option<&CollectionSettings>,
) -> Result<Vec<String>, ScanRefusal> {
    crate::pyscan::on_big_stack(
        || selectable_test_items_inner(source, settings),
        || crate::pyscan::ScanRefusal::new("the scan's reading did not finish"),
    )
}

fn selectable_test_items_inner(
    source: &str,
    settings: Option<&CollectionSettings>,
) -> Result<Vec<String>, ScanRefusal> {
    let fallback = default_settings();
    let settings = settings.unwrap_or(&fallback);
    let tree = parse_for_select(source)?;
    if module_has_fixture_class(&tree) {
        return Ok(Vec::new());
    }
    let bindings = unittest_bindings(&tree);
    let mut classes: HashMap<String, &Stmt> = HashMap::new();
    let mut functions: HashMap<String, &Stmt> = HashMap::new();
    for node in &tree.body {
        if is_classdef(node) {
            classes.insert(def_name(node).to_string(), node);
        } else if is_funcdef(node) {
            functions.insert(def_name(node).to_string(), node);
        }
    }
    let tuple_bindings = tuple_bindings(&tree);
    selector_chain_guard(&classes, &bindings, &tuple_bindings, settings)?;
    let standings = test_standings(&tree, &classes);
    if standings.module {
        return Ok(Vec::new());
    }
    let body_withheld = all_body_withheld_methods(&tree);
    let mut items: Vec<String> = Vec::new();
    let mut seen_functions: HashSet<String> = HashSet::new();
    for node in &tree.body {
        if is_funcdef(node) {
            let name = def_name(node);
            if seen_functions.contains(name) {
                continue;
            }
            seen_functions.insert(name.to_string());
            let bound = functions[name];
            if function_name_matches(name, settings)
                && !is_fixture_definition(def_decorators(bound))
                && !standings.withheld_defs.contains(&bound.id)
                && !items.iter().any(|item| item == name)
            {
                items.push(name.to_string());
            }
        } else if is_classdef(node)
            && classes.get(def_name(node)).map(|held| held.id) == Some(node.id)
            && !class_test_withheld(node, &classes, &standings)
            && class_yields_methods(node, &classes, &bindings, &tuple_bindings, settings)
        {
            let exclude_fixtures = !is_testcase_class(node, &classes, &bindings, &HashSet::new());
            let nodes = test_method_nodes(node, &classes, &HashSet::new());
            for name in test_method_names(node, &classes, settings, exclude_fixtures) {
                if let Some((_, member)) = nodes.iter().find(|(held, _)| *held == name) {
                    if body_withheld.contains(&member.id)
                        || standings.withheld_methods.contains(&member.id)
                    {
                        continue;
                    }
                }
                let selector = format!("{}::{}", def_name(node), name);
                if !items.contains(&selector) {
                    items.push(selector);
                }
            }
        }
    }
    Ok(items)
}

/// Whether a definition name reads as test shaped under
/// the settings in force.
fn shaped_name(name: &str, settings: &CollectionSettings) -> bool {
    match &settings.python_functions {
        Some(patterns) => name_matches(name, patterns),
        None => name.starts_with("test"),
    }
}

/// Return True when a file holds test shaped definitions
/// the selector did not name, beside at least one named
/// item.
pub fn has_unselected_test_shapes(
    source: &str,
    items: &[String],
    settings: Option<&CollectionSettings>,
) -> Result<bool, ScanRefusal> {
    crate::pyscan::on_big_stack(
        || has_unselected_test_shapes_inner(source, items, settings),
        || crate::pyscan::ScanRefusal::new("the scan's reading did not finish"),
    )
}

fn has_unselected_test_shapes_inner(
    source: &str,
    items: &[String],
    settings: Option<&CollectionSettings>,
) -> Result<bool, ScanRefusal> {
    let fallback = default_settings();
    let settings = settings.unwrap_or(&fallback);
    let tree = parse_for_select(source)?;
    if module_has_fixture_class(&tree) {
        return Ok(false);
    }
    let mut classes: HashMap<String, &Stmt> = HashMap::new();
    for node in &tree.body {
        if is_classdef(node) {
            classes.insert(def_name(node).to_string(), node);
        }
    }
    let standings = test_standings(&tree, &classes);
    if standings.module {
        return Ok(false);
    }
    let tuple_bindings = tuple_bindings(&tree);
    let unittest_bindings = unittest_bindings(&tree);
    let body_withheld = all_body_withheld_methods(&tree);
    let mut shaped: usize = 0;
    let mut top_level: Vec<(String, bool)> = Vec::new();
    for node in &tree.body {
        if is_funcdef(node) {
            let counts = !is_fixture_definition(def_decorators(node))
                && shaped_name(def_name(node), settings)
                && !standings.withheld_defs.contains(&node.id);
            let name = def_name(node).to_string();
            if let Some(entry) = top_level.iter_mut().find(|(held, _)| *held == name) {
                entry.1 = counts;
            } else {
                top_level.push((name, counts));
            }
        }
    }
    shaped += top_level.iter().filter(|(_, counts)| *counts).count();
    for node in crate::pywalk::walk(&tree) {
        let Some(stmt) = node.as_stmt() else { continue };
        if !is_classdef(stmt) {
            continue;
        }
        let class_withheld = class_test_withheld(stmt, &classes, &standings);
        let class_refused = constructor_refused(stmt, &classes, &tuple_bindings)
            && !is_testcase_class(stmt, &classes, &unittest_bindings, &HashSet::new());
        let mut methods: Vec<(String, bool)> = Vec::new();
        for member in def_body(stmt) {
            if is_funcdef(member) {
                let counts = !is_fixture_definition(def_decorators(member))
                    && shaped_name(def_name(member), settings)
                    && !class_withheld
                    && !class_refused
                    && !body_withheld.contains(&member.id)
                    && !standings.withheld_methods.contains(&member.id);
                let name = def_name(member).to_string();
                if let Some(entry) = methods.iter_mut().find(|(held, _)| *held == name) {
                    entry.1 = counts;
                } else {
                    methods.push((name, counts));
                }
            }
        }
        shaped += methods.iter().filter(|(_, counts)| *counts).count();
    }
    Ok(shaped > items.len())
}
