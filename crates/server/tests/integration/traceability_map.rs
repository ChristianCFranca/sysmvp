//! The trace queries against the real standard library: which side each relationship family is on,
//! what is inherited, what a chain lacks, and what a cursor means.

use std::sync::Arc;

use sysml_query::resolved_slice::{
    PublishedModel, QueryAnswer, SymbolId, TextPosition, TraceFocus, TraceGap, TraceLateralRole,
    TraceLevel, TraceSide, TraceTarget,
};

use crate::common::{stdlib_cli, with_isolated_data_dir};

struct Model {
    source: String,
    uri: String,
    model: Arc<PublishedModel>,
}

impl Model {
    fn load(source: &str) -> Self {
        let workspace = tempfile::tempdir().expect("workspace");
        let file = workspace.path().join("model.sysml");
        std::fs::write(&file, source).expect("model");
        let snapshot = spec42::host_snapshot::load_snapshot_for_paths(
            &stdlib_cli(),
            &file,
            Some(workspace.path()),
            false,
        )
        .expect("the model publishes");
        Self {
            source: source.to_owned(),
            uri: url::Url::from_file_path(&file).expect("uri").to_string(),
            model: snapshot.published_model_arc(),
        }
    }

    fn element(&self, qualified_name: &str) -> SymbolId {
        let QueryAnswer::Resolved(all) = self.model.inspection().all_elements().answer else {
            panic!("elements");
        };
        all.iter()
            .map(|element| element.entry.identity)
            .find(|symbol| {
                // A redefinition without a name of its own is known by the one it takes.
                self.model.trace().element(*symbol).is_some_and(|found| {
                    let path = found.owners.iter().chain(&found.name);
                    path.map(|name| &**name).eq(qualified_name.split("::"))
                })
            })
            .unwrap_or_else(|| panic!("{qualified_name} is not declared"))
    }

    fn name(&self, symbol: SymbolId) -> String {
        self.model
            .trace()
            .element(symbol)
            .and_then(|element| element.name)
            .map_or_else(|| "?".to_owned(), String::from)
    }

    fn target(&self, target: &TraceTarget) -> String {
        match target {
            TraceTarget::Element(symbol) => self.name(*symbol),
            TraceTarget::Unresolved { authored } => format!("{authored}?"),
        }
    }

    /// The neighbours of one element on one side: `kind target`, then `via` and the chain.
    fn side(&self, element: &str, side: TraceSide) -> Vec<String> {
        self.level(self.element(element), side)
    }

    fn level(&self, symbol: SymbolId, side: TraceSide) -> Vec<String> {
        self.rows(&self.read(symbol, &[], side))
    }

    fn read(&self, symbol: SymbolId, within: &[SymbolId], side: TraceSide) -> TraceLevel {
        match self.model.trace().level(symbol, within, side).answer {
            QueryAnswer::Resolved(level) => level,
            other => panic!("{other:?}"),
        }
    }

    /// The level below the rows that lead from `element` to each of `path`, and what it lacks.
    fn below(&self, element: &str, side: TraceSide, path: &[&str]) -> (Vec<String>, Vec<TraceGap>) {
        let mut level = self.read(self.element(element), &[], side);
        for name in path {
            let row = level
                .neighbours
                .iter()
                .find(|row| self.target(&row.target) == *name)
                .unwrap_or_else(|| panic!("{name} not in {:?}", self.rows(&level)));
            let TraceTarget::Element(symbol) = row.target else {
                panic!("{name}");
            };
            let next = self.read(symbol, &row.within, side);
            assert_eq!(
                row.continues,
                !next.neighbours.is_empty(),
                "{path:?} {name}"
            );
            assert_eq!(row.gaps, next.gaps, "{path:?} {name}");
            level = next;
        }
        (self.rows(&level), level.gaps.to_vec())
    }

    fn rows(&self, level: &TraceLevel) -> Vec<String> {
        level
            .neighbours
            .iter()
            .map(|row| {
                let mut text = format!(
                    "{} {}",
                    row.relation.kind.as_str(),
                    self.target(&row.target)
                );
                if let Some(via) = row.via {
                    text += &format!(" via {}", self.name(via));
                }
                if let Some(path) = &row.path {
                    text += &format!(" as {path}");
                }
                if let Some(path) = &row.own_path {
                    text += &format!(" of {path}");
                }
                text
            })
            .collect()
    }

    fn why(&self, element: &str) -> Vec<String> {
        self.side(element, TraceSide::Why)
    }

    fn how(&self, element: &str) -> Vec<String> {
        self.side(element, TraceSide::How)
    }

    fn generals(&self, element: &str) -> Vec<String> {
        let trace = self.model.trace();
        trace
            .generals(self.element(element))
            .iter()
            .map(|general| {
                let owner = general.owner.and_then(|owner| trace.spelling(owner));
                let name = trace.spelling(general.identity).expect("name");
                match owner {
                    Some(owner) => format!("{:?} {owner}::{name}", general.kind),
                    None => format!("{:?} {name}", general.kind),
                }
            })
            .collect()
    }

    fn gaps(&self, element: &str, side: TraceSide) -> Vec<TraceGap> {
        self.read(self.element(element), &[], side).gaps.to_vec()
    }

    fn related(&self, element: &str) -> Vec<String> {
        let QueryAnswer::Resolved(rows) = self.model.trace().laterals(self.element(element)).answer
        else {
            panic!("laterals");
        };
        rows.iter()
            .map(|row| {
                let role = match row.role {
                    TraceLateralRole::Supplier => "on",
                    TraceLateralRole::Client => "from",
                    TraceLateralRole::Peer => "with",
                };
                let keyword = row.relation.keyword.as_deref().unwrap_or("-");
                format!(
                    "{} {keyword} {role} {}",
                    row.relation.kind.as_str(),
                    self.target(&row.target)
                )
            })
            .collect()
    }

    /// What the cursor means at the first `marker` of the source, `|` marking the character.
    fn cursor(&self, marker: &str) -> String {
        let skip = marker.find('|').expect("a cursor");
        let text = marker.replacen('|', "", 1);
        let offset = self.source.find(&text).expect("the marker is in the model") + skip;
        let before = &self.source[..offset];
        let position = TextPosition {
            line: before.matches('\n').count() as u32,
            character: before.len() as u32 - before.rfind('\n').map_or(0, |at| at as u32 + 1),
        };
        match self.model.trace().focus_at(&self.uri, position).answer {
            QueryAnswer::Resolved(Some(TraceFocus::Element(symbol))) => self.name(symbol),
            QueryAnswer::Resolved(Some(TraceFocus::Relation(relation))) => {
                let symbol = relation.identity.expect("a declared relationship");
                format!(
                    "{}: {:?} <- {:?}",
                    relation.kind.as_str(),
                    self.level(symbol, TraceSide::Why),
                    self.level(symbol, TraceSide::How)
                )
            }
            QueryAnswer::Resolved(None) => "nothing".to_owned(),
            other => panic!("{other:?}"),
        }
    }
}

const RELATIONS: &str = r#"package P {
    private import ModelingMetadata::*;
    private import RequirementDerivation::*;

    concern keepControl;
    use case emergencyStop { include use case pressPedal; include releasePedal; }
    use case releasePedal;

    requirement need { frame keepControl; }
    requirement root;
    requirement leaf;
    requirement def Response { requirement delay; }
    requirement response : Response;
    requirement group { requirement inner; require response; }

    action modulate { action measure; perform report; }
    action report;
    state def Modes { do report; state on; }

    part def Controller {
        perform modulate;
        exhibit state modes : Modes;
        satisfy response;
    }
    part brakes {
        part controller : Controller;
        part caliper { satisfy requirement grip : Response by controller; }
        part pump { action pressurize; }
    }
    satisfy root by brakes.controller.modulate;
    not satisfy leaf by brakes.pump;
    satisfy missing by brakes.pump;

    #derivation connection { end #original ::> need; end #derive ::> root; end #derive ::> leaf; }
    #refinement dependency from modulate to emergencyStop;
    dependency from modulate to brakes::pump;
    allocate modulate to brakes.pump;
    allocation both allocate (from ::> report, to ::> brakes.caliper);

    verification def Bench { objective { verify root; } }
    verification bench : Bench;
}
"#;

#[test]
fn each_relationship_has_one_side() {
    with_isolated_data_dir(|| {
        let model = Model::load(RELATIONS);
        // A part exists for what it performs, exhibits and satisfies, its definition's included.
        assert_eq!(
            model.why("P::brakes::controller"),
            [
                "perform modulate via Controller",
                "exhibit modes via Controller",
                "satisfy response via Controller",
                "satisfy grip",
            ]
        );
        assert!(model.how("P::brakes::controller").is_empty());
        // `by brakes.controller.modulate` names the performed action through the part.
        assert_eq!(
            model.why("P::modulate"),
            [
                "refinement emergencyStop",
                "satisfy root of brakes.controller.modulate",
            ]
        );
        assert_eq!(
            model.how("P::modulate"),
            [
                "perform controller via Controller",
                "call report",
                "allocation pump as brakes.pump",
                "step measure",
            ]
        );
        assert_eq!(model.why("P::report"), ["call modulate", "call Modes"]);
        assert_eq!(
            model.how("P::report"),
            ["allocation caliper as brakes.caliper"]
        );
        assert_eq!(model.why("P::root"), ["derivation need"]);
        assert_eq!(
            model.how("P::root"),
            [
                "satisfy modulate as brakes.controller.modulate",
                "verification bench via Bench",
            ]
        );
        assert_eq!(model.why("P::need"), ["frame keepControl"]);
        assert_eq!(model.how("P::keepControl"), ["frame need"]);
        assert_eq!(
            model.how("P::emergencyStop"),
            [
                "include pressPedal",
                "include releasePedal",
                "refinement modulate"
            ]
        );
        assert_eq!(model.why("P::releasePedal"), ["include emergencyStop"]);
        assert_eq!(model.why("P::group::inner"), ["subrequirement group"]);
        assert_eq!(
            model.how("P::group"),
            ["subrequirement inner", "subrequirement response"]
        );
        assert_eq!(
            model.how("P::response"),
            [
                "satisfy controller via Controller",
                "subrequirement delay via Response"
            ]
        );
        assert_eq!(
            model.why("P::brakes::pump"),
            [
                "perform pressurize",
                "allocation modulate",
                "satisfy missing?",
                "not-satisfy leaf",
            ]
        );
        assert_eq!(
            model.how("P::Modes"),
            ["call report", "step on", "usage modes"]
        );
        assert_eq!(model.related("P::modulate"), ["dependency - on pump"]);
        assert_eq!(
            model.related("P::brakes::pump"),
            ["dependency - from modulate"]
        );
    });
}

#[test]
fn a_gap_is_what_the_model_does_not_state() {
    with_isolated_data_dir(|| {
        let model = Model::load(RELATIONS);
        use TraceGap::{ChainStops, NotSatisfied, NotVerified};
        for (element, side, gaps) in [
            ("P::need", TraceSide::Why, &[][..]),
            ("P::keepControl", TraceSide::Why, &[]),
            ("P::group", TraceSide::Why, &[ChainStops]),
            // Its usage carries on the chain.
            ("P::Modes", TraceSide::Why, &[]),
            // What it is broken into is satisfied and verified there.
            ("P::need", TraceSide::How, &[]),
            ("P::group", TraceSide::How, &[]),
            ("P::root", TraceSide::How, &[]),
            // Only a `not satisfy` names it.
            ("P::leaf", TraceSide::How, &[NotSatisfied, NotVerified]),
            (
                "P::group::inner",
                TraceSide::How,
                &[NotSatisfied, NotVerified],
            ),
            // `response` is satisfied, and with it what it contains.
            (
                "P::Response::delay",
                TraceSide::How,
                &[NotSatisfied, NotVerified],
            ),
        ] {
            assert_eq!(model.gaps(element, side), gaps, "{element} {side:?}");
        }
    });
}

#[test]
fn a_cursor_means_the_name_under_it_or_the_statement_around_it() {
    with_isolated_data_dir(|| {
        let model = Model::load(RELATIONS);
        for (cursor, focus) in [
            ("part contr|oller", "controller"),
            ("part controller : Contr|oller", "Controller"),
            ("|part controller", "controller"),
            ("perform mod|ulate", "modulate"),
            ("satisfy ro|ot by", "root"),
            (
                "sat|isfy root by",
                r#"satisfy: ["satisfy root"] <- ["satisfy modulate as brakes.controller.modulate"]"#,
            ),
            (
                "ver|ify root",
                r#"verification: ["verification root"] <- ["verification Bench"]"#,
            ),
            // The keyword of a marked relationship means the relationship.
            (
                "#refi|nement",
                r#"refinement: ["refinement emergencyStop"] <- ["refinement modulate"]"#,
            ),
            (
                "#deriv|ation connection",
                r#"derivation: ["derivation need"] <- ["derivation root", "derivation leaf"]"#,
            ),
            (
                "end #orig|inal",
                r#"derivation: ["derivation need"] <- ["derivation root", "derivation leaf"]"#,
            ),
            ("obj|ective", "Bench"),
            (
                "    |#derivation connection",
                r#"derivation: ["derivation need"] <- ["derivation root", "derivation leaf"]"#,
            ),
            ("private import Mod|elingMetadata", "nothing"),
            ("requirement root;\n  |", "nothing"),
            ("package |P", "P"),
        ] {
            assert_eq!(model.cursor(cursor), focus, "{cursor}");
        }
    });
}

/// SysML 9.3.2, 9.6.2: a project keyword whose metadata specializes `#derivation` or `#refinement`
/// is one, by what its `baseType` or its definition specializes. Any other has no direction.
#[test]
fn a_project_keyword_means_what_it_specializes() {
    with_isolated_data_dir(|| {
        let model = Model::load(
            r#"package K {
    private import ModelingMetadata::*;
    private import RequirementDerivation::*;
    metadata def <flowdown> FlowDown :> DerivationMetadata;
    metadata def <detail> Detail :> Refinement;
    metadata def <conflict> Conflict;

    requirement a; requirement b; requirement c;
    action rough; action precise;
    #flowdown connection { end #original ::> a; end #derive ::> b; }
    #detail dependency from precise to rough;
    #conflict connection c1 connect (a, b, c);
    #conflict dependency from a to c;
    connection plain connect a to c;
    #derivation connection def Rule { end #original o : General; end #derive d : Special; }
    requirement def General; requirement def Special;
    requirement special : Special;
}
"#,
        );
        assert_eq!(model.why("K::b"), ["derivation a"]);
        assert_eq!(model.how("K::a"), ["derivation b"]);
        assert_eq!(model.why("K::precise"), ["refinement rough"]);
        assert_eq!(
            model.related("K::a"),
            [
                "dependency conflict on c",
                "connection conflict with b",
                "connection conflict with c",
            ]
        );
        // A connection definition says what its usages may relate, and relates nothing itself.
        assert!(model.why("K::special").is_empty());
        assert!(model.how("K::General").is_empty());
    });
}

#[test]
fn a_usage_replaces_what_it_redefines_and_keeps_the_rest() {
    with_isolated_data_dir(|| {
        let model = Model::load(
            r#"package R {
    requirement def Base { requirement kept; requirement changed; }
    requirement def Special :> Base { requirement :>> changed; }
    requirement special : Special;
    requirement general;
    requirement specific :> general;
    requirement source;
    #RequirementDerivation::derivation connection {
        end #RequirementDerivation::original ::> source;
        end #RequirementDerivation::derive ::> general;
    }
    part p; satisfy general by p;
    requirement x; requirement y;
    dependency from x to x;
}
"#,
        );
        assert_eq!(
            model.how("R::special"),
            [
                "subrequirement kept via Base",
                "subrequirement changed via Special"
            ]
        );
        // Every `specific` is a `general`, so it shares the reason; satisfying one `general` does
        // not satisfy the `specific` one.
        assert_eq!(model.why("R::specific"), ["derivation source via general"]);
        assert!(model.how("R::specific").is_empty());
    });
}

/// The index is built by the first query and kept: later answers must not depend on the order of
/// the questions, nor differ from those of a publication that was asked nothing before.
#[test]
fn answers_do_not_depend_on_what_was_asked_before() {
    with_isolated_data_dir(|| {
        let warm = Model::load(RELATIONS);
        let elements = [
            "P::modulate",
            "P::root",
            "P::brakes::controller",
            "P::emergencyStop",
            "P::response",
        ];
        let forward = elements.map(|element| (warm.why(element), warm.how(element)));
        let mut reversed = elements;
        reversed.reverse();
        let mut backward = reversed.map(|element| {
            let how = warm.how(element);
            (warm.why(element), how)
        });
        backward.reverse();
        assert_eq!(forward, backward);
        let cold = Model::load(RELATIONS);
        assert_eq!(
            cold.why("P::brakes::controller"),
            warm.why("P::brakes::controller")
        );
    });
}

/// Forms that state a relationship indirectly: a chain, a redefinition without a keyword, an
/// objective, a branch, an alias.
#[test]
fn each_form_of_a_statement_reaches_the_element_it_means() {
    with_isolated_data_dir(|| {
        let model = Model::load(
            r#"package F {
    private import DerivationConnections::*;
    requirement stop; requirement grip; requirement cool;

    part def Engine; part def Car { part engine : Engine; perform action drive; }
    part car : Car; part other : Car { :>> drive; }
    satisfy stop by car.engine;

    part station { exhibit running; } state running;
    connection def Flow :> Derivation {
        end source :>> originalRequirement; end target :>> derivedRequirements;
    }
    connection flow : Flow connect stop to grip;

    allocation def Rule { end part from : Engine; end part to : Engine; }
    part engine1 : Engine;

    concern comfort; action spin;
    use case trip { objective { frame comfort; } }
    action cycle { if true { perform spin; } }

    part def Mill { part motor; } part mill : Mill { part :>> motor; }
    satisfy cool by mill.motor;
    alias Cooling for cool;

    part 'it\'s'; part 'a::b' { part inner; }
    satisfy cool by 'it\'s'; satisfy cool by 'a::b'.inner;

    package Lib { action press; part unit { part pump; } }
    allocate Lib::press to Lib::unit.pump;
}
"#,
        );
        // Only the engine of `car` satisfies, not every engine.
        assert_eq!(model.why("F::Car::engine"), ["satisfy stop of car.engine"]);
        assert!(model.why("F::Engine").is_empty());
        assert!(model.why("F::engine1").is_empty());
        assert_eq!(model.why("F::other"), ["perform drive"]);
        assert_eq!(model.why("F::station"), ["exhibit running"]);
        assert_eq!(model.why("F::grip"), ["derivation stop"]);
        assert_eq!(model.how("F::comfort"), ["frame trip"]);
        assert_eq!(model.why("F::spin"), ["call cycle"]);
        // The redefined motor names only its mill's.
        assert_eq!(model.how("F::Mill::motor"), ["specialization motor"]);
        assert_eq!(
            model.how("F::cool"),
            [
                "satisfy motor as mill.motor",
                "satisfy it's",
                "satisfy inner as 'a::b'.inner",
            ]
        );
        for (cursor, focus) in [
            ("by ca|r.engine", "car"),
            ("by car.eng|ine", "engine"),
            ("by mill.mot|or", "motor"),
            ("part 'it|\\'s'", "it's"),
            ("by 'it|\\'s'", "it's"),
            ("by 'a::|b'.inner", "a::b"),
            ("allocate Lib|::press", "press"),
            ("to Li|b::unit.pump", "unit"),
            ("to Lib::un|it.pump", "unit"),
            ("to Lib::unit.pu|mp", "pump"),
            ("alias Cool|ing", "cool"),
        ] {
            assert_eq!(model.cursor(cursor), focus, "{cursor}");
        }
    });
}

/// What a usage says of a feature it inherits holds of its own feature, not of every one; and below
/// an inherited member, another usage's redefinition of it is not its own.
#[test]
fn an_inherited_member_keeps_its_context() {
    with_isolated_data_dir(|| {
        let model = Model::load(
            r#"package C {
    requirement stop; requirement tow;
    part def Car { part engine; }
    part truck : Car { satisfy stop by engine; }
    part bus : Car { part :>> engine; }
    part def Van :> Car { satisfy tow by engine; }
    part van : Van { part :>> engine; }

    requirement def Set { requirement one; }
    requirement first : Set { requirement :>> one; }
    requirement second : Set;
    requirement third : Set;
    verification bench { objective { verify first.one; } }
    part station { part pump; }
    satisfy stop by station.pump;
    satisfy third by station.pump;

    action act; state lit; use case brew; concern care;
    part def P { perform act; exhibit lit; }
    part p : P { perform action :>> act; exhibit state :>> lit { state extra; } }
    use case def U { include brew; }
    use case u : U { include use case better :>> brew; }
    requirement def F { frame care; }
    requirement f : F { frame concern :>> care; }

    action whole { if true action branch { action inner; } calc sum; }
}
"#,
        );
        assert_eq!(
            model.why("C::Car::engine"),
            ["satisfy stop of truck.engine", "satisfy tow of Van::engine"]
        );
        assert!(model.why("C::bus::engine").is_empty());
        assert_eq!(model.why("C::van::engine"), ["satisfy tow via engine"]);
        // `station` declares its pump: the chain is no other context.
        assert_eq!(
            model.why("C::station::pump"),
            ["satisfy stop", "satisfy third"]
        );
        use TraceGap::{NotSatisfied, NotVerified};
        assert_eq!(
            model.below("C::second", TraceSide::How, &["one"]),
            (vec![], vec![NotSatisfied, NotVerified])
        );
        assert_eq!(
            model.below("C::third", TraceSide::How, &["one"]),
            (vec![], vec![NotVerified])
        );

        assert_eq!(model.why("C::p"), ["perform act", "exhibit lit"]);
        assert_eq!(model.how("C::act"), ["perform p"]);
        assert_eq!(model.why("C::p::lit::extra"), ["step lit as p.lit"]);
        assert_eq!(model.how("C::u"), ["include better"]);
        assert_eq!(model.why("C::f"), ["frame care"]);
        assert_eq!(model.how("C::whole"), ["step branch", "step sum"]);
        assert_eq!(model.why("C::whole::branch"), ["step whole"]);
    });
}

/// A chain goes on with the usage it came through, and not with every usage of the definition.
#[test]
fn a_context_holds_for_the_whole_chain() {
    with_isolated_data_dir(|| {
        let model = Model::load(
            r#"package C {
    private import RequirementDerivation::*;
    concern cc; requirement need { frame cc; }
    requirement def Spec { requirement mass { requirement dry; } }
    requirement spec : Spec; requirement other : Spec;
    #derivation connection { end #original ::> need; end #derive ::> spec; }
    part car; part dash; part shell;
    satisfy spec.mass by car;
    satisfy other.mass by dash;
    satisfy spec.mass.dry by shell;

    use case uc; action def Drive { action brake; }
    action drive : Drive; action park : Drive;
    allocate uc to drive;
    part pedal { perform drive.brake; }
    state def Modes { state on; } state modes : Modes;
    part panel { exhibit modes.on; }

    requirement def RD { requirement sub { requirement leaf; } }
    requirement r7 : RD { requirement :>> sub { requirement :>> leaf; } }
    requirement r8 : RD; requirement r9 : RD;
    verification v { objective { verify r7.sub.leaf; verify r9.sub.leaf; } }

    requirement q;
    part def Engine { part pump; } part def Car { part engine : Engine; }
    part def Van :> Car { satisfy q by engine.pump; }
    part v1 : Van { part :>> engine { part :>> pump; } }
    part v2 : Van; part plain : Car { part :>> engine { part :>> pump; } }

    requirement s1 : Spec; requirement s2 : Spec;
    #derivation connection { end #original ::> s1.mass; end #derive ::> s2.mass; }

    part def A { perform action act { action one; } }
    part b : A { perform action :>> act { action two; } }
    part d :> b { perform action :>> act { action three; } }
}
"#,
        );
        use TraceGap::{ChainStops, NotSatisfied, NotVerified};
        use TraceSide::{How, Why};
        let rows = |element, side, path: &[&str]| model.below(element, side, path).0;
        assert_eq!(model.why("C::car"), ["satisfy mass as spec.mass"]);
        assert_eq!(rows("C::car", Why, &["mass"]), ["subrequirement spec"]);
        assert_eq!(rows("C::car", Why, &["mass", "spec"]), ["derivation need"]);
        assert_eq!(rows("C::car", Why, &["mass", "spec", "need"]), ["frame cc"]);
        assert_eq!(
            rows("C::shell", Why, &["dry", "mass", "spec"]),
            ["derivation need"]
        );
        // Nothing derives `other`.
        assert_eq!(
            model.below("C::dash", Why, &["mass", "other"]),
            (vec![], vec![ChainStops])
        );
        // Back down, the masses are those of `spec`.
        assert_eq!(
            model.below("C::spec", How, &["mass"]).0,
            ["satisfy car", "subrequirement dry"]
        );
        assert_eq!(
            model.below("C::spec", How, &["mass", "dry"]).0,
            ["satisfy shell"]
        );

        assert_eq!(rows("C::pedal", Why, &["brake"]), ["step drive"]);
        assert_eq!(
            rows("C::pedal", Why, &["brake", "drive"]),
            ["allocation uc"]
        );
        assert_eq!(rows("C::panel", Why, &["on"]), ["step modes"]);

        assert_eq!(
            model.below("C::r8", How, &["sub", "leaf"]),
            (vec![], vec![NotSatisfied, NotVerified])
        );
        assert_eq!(
            model.below("C::r9", How, &["sub", "leaf"]),
            (vec!["verification v".to_owned()], vec![NotSatisfied])
        );
        assert_eq!(rows("C::r7", How, &["sub", "leaf"]), ["verification v"]);

        assert_eq!(model.why("C::v1::engine::pump"), ["satisfy q via pump"]);
        assert!(model.why("C::plain::engine::pump").is_empty());

        // One `mass` derives from the other: this is no loop.
        assert_eq!(rows("C::s2", How, &[]), ["subrequirement mass via Spec"]);
        assert_eq!(
            rows("C::s1", How, &["mass"]),
            ["derivation mass as s2.mass", "subrequirement dry"]
        );

        assert!(model.how("C::d::act").contains(&"perform d".to_owned()));
        assert_eq!(model.gaps("C::d::act", Why), [ChainStops]);
    });
}

/// `allocate p to p` states a loop, and the element is not without a chain.
#[test]
fn an_element_linked_to_itself_is_shown() {
    with_isolated_data_dir(|| {
        let model = Model::load("package L { part p; allocate p to p; }");
        assert_eq!(model.why("L::p"), ["allocation p"]);
        assert_eq!(model.how("L::p"), ["allocation p"]);
        assert!(model.gaps("L::p", TraceSide::Why).is_empty());
    });
}

/// SysML 7.6.3: specializing states no reason, so it is not on the Why side. The element names what
/// its author wrote that it specializes, and How goes down to the more specific ones, definitions
/// too, each with its own usages.
#[test]
fn an_element_names_what_it_specializes() {
    let model = Model::load(
        r#"package S {
    requirement def Limit; requirement def Tested;
    requirement def VehicleLimit :> Limit;
    requirement def TruckLimit :> VehicleLimit, Tested;
    requirement limit : VehicleLimit;
    requirement strict :> limit;
    requirement group { requirement member; }
    requirement special :> group { requirement :>> member; }
    part car; part mine ::> car;
}
"#,
    );
    for (element, generals) in [
        ("S::Limit", vec![]),
        ("S::VehicleLimit", vec!["Specializes Limit"]),
        (
            "S::TruckLimit",
            vec!["Specializes VehicleLimit", "Specializes Tested"],
        ),
        ("S::limit", vec![]),
        ("S::strict", vec!["Subsets limit"]),
        ("S::special::member", vec!["Redefines group::member"]),
        ("S::mine", vec!["References car"]),
    ] {
        assert_eq!(model.generals(element), generals, "{element}");
    }
    assert!(model.why("S::VehicleLimit").is_empty());
    assert_eq!(model.how("S::Limit"), ["specialization VehicleLimit"]);
    assert_eq!(
        model.how("S::VehicleLimit"),
        ["usage limit", "specialization TruckLimit"]
    );
}
