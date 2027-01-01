//! Published README claims → CVL1. No crate name appears in a disease rule.

use crate::scan::{has_denominator, has_failure_word, has_success_adjective};
use constraint_vacuity_lint::{
    Constraint, ConstraintSet, FieldCondition, FieldDecl, GroundFact, Grounding, PredicateDecl,
    PredicateUse, RightDecl, Role, ValueKind, Witness, WitnessField,
};

fn headline_rate(id: &str, failure_mode: &str) -> Constraint {
    let mut c = Constraint::prohibition(id);
    c.guards.push(FieldCondition::Declared {
        field: "claim_count".to_string(),
    });
    c.forbids.push(FieldCondition::OutOfRange {
        field: "claim_count".to_string(),
        min: 0,
        max: 0,
    });
    c.failure_mode = Some(failure_mode.to_string());
    c.witness = Some(Witness::new(vec![WitnessField {
        field: "claim_count".to_string(),
        kind: ValueKind::Int,
        value: 1,
    }]));
    c
}

fn headline_vacuous(id: &str) -> Constraint {
    let mut c = Constraint::prohibition(id);
    c.guards.push(FieldCondition::Declared {
        field: "claim_count".to_string(),
    });
    c.forbids.push(FieldCondition::OutOfRange {
        field: "claim_count".to_string(),
        min: 0,
        max: 0,
    });
    c
}

/// Compile a README into a CVL1 constraint set.
pub fn compile_cvl(readme: &str) -> ConstraintSet {
    let mut set = ConstraintSet::new();
    set.fields
        .push(FieldDecl::new("claim_count", vec![ValueKind::Int]));

    let has_failure = has_failure_word(readme);
    let has_denom = has_denominator(readme);
    let success = has_success_adjective(readme);

    if success && !has_denom {
        set.constraints
            .push(headline_vacuous("C-HEADLINE-NO-DENOM"));
    } else if has_failure && has_denom {
        set.constraints.push(headline_rate(
            "C-HEADLINE-RATE",
            "a published certificate rate whose named failure count is nonzero",
        ));
    } else if has_denom {
        set.constraints.push(headline_rate(
            "C-HEADLINE-RATE",
            "a published rate whose numerator misses the declared trial count",
        ));
    } else {
        set.constraints
            .push(headline_vacuous("C-HEADLINE-UNREADABLE-CLAIM"));
    }

    // D2 shape: "certified … checkable" with no independent verify on the surface.
    let certified_checkable = {
        let l = readme.to_ascii_lowercase();
        if let Some(at) = l.find("certified") {
            l[at..].contains("checkable")
                && l[at..]
                    .find("checkable")
                    .map(|rel| rel <= 40 + "certified".len())
                    .unwrap_or(false)
        } else {
            false
        }
    };
    if certified_checkable && !readme.contains("verify(") {
        let fact = GroundFact {
            predicate: "solve".to_string(),
            about: "solve".to_string(),
            conditions: vec![FieldCondition::Declared {
                field: "claim_count".to_string(),
            }],
        };
        set.predicates
            .push(PredicateDecl::new("solve", vec![fact.clone()]));
        set.rights.push(RightDecl {
            id: "R-CERTIFIED-DERIVED".to_string(),
            permit_predicate: "may_certify".to_string(),
            exercise_predicate: None,
            subject_kind: "solve".to_string(),
            grounding: Grounding::Derived { facts: vec![fact] },
        });
        let mut c = Constraint::prohibition("C-CERTIFIED-RIGHT-HELD");
        c.guards.push(FieldCondition::Declared {
            field: "claim_count".to_string(),
        });
        c.forbids.push(FieldCondition::Equals {
            field: "claim_count".to_string(),
            value: 0,
        });
        c.requirements
            .push(PredicateUse::new("may_certify", Role::Requirement, false));
        c.failure_mode = Some(
            "a solve that holds no certified right and carries the reserved count 0".to_string(),
        );
        c.witness = Some(Witness::new(vec![WitnessField {
            field: "claim_count".to_string(),
            kind: ValueKind::Int,
            value: 0,
        }]));
        set.constraints.push(c);
    }

    set
}
