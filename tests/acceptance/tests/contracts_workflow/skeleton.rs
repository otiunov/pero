//! Cases 1 and 3: the public path of every item and the traits of every type (specification,
//! G1 and G2).

use std::any::type_name;
use std::fmt::Debug;

use pero_contracts::workflow::{
    Concurrency, DEFAULT_GRACE, Defaults, EnvNameError, Hook, LATER_FIELDS, LaterField, LaterPlace,
    Notify, NotifyMode, OnOverlap, ParamDef, ParamName, ParamNameError, ParamType, ParamValue,
    ParamValueError, PoolName, ResultCheck, Retries, Schedule, SecretName, Step, StepSettings,
    VarName, WORKFLOW_FORMAT, Workflow, later_field, workflow_schema,
};
use pero_contracts::{Duration, FormatVersion};

#[test]
fn case_01_every_item_is_reached_through_the_workflow_module() {
    let types = [
        type_name::<Concurrency>(),
        type_name::<Defaults>(),
        type_name::<EnvNameError>(),
        type_name::<Hook>(),
        type_name::<LaterField>(),
        type_name::<LaterPlace>(),
        type_name::<Notify>(),
        type_name::<NotifyMode>(),
        type_name::<OnOverlap>(),
        type_name::<ParamDef>(),
        type_name::<ParamName>(),
        type_name::<ParamNameError>(),
        type_name::<ParamType>(),
        type_name::<ParamValue>(),
        type_name::<ParamValueError>(),
        type_name::<PoolName>(),
        type_name::<ResultCheck>(),
        type_name::<Retries>(),
        type_name::<Schedule>(),
        type_name::<SecretName>(),
        type_name::<Step>(),
        type_name::<StepSettings>(),
        type_name::<VarName>(),
        type_name::<Workflow>(),
    ];
    assert!(types.iter().all(|name| !name.is_empty()));

    let grace: Duration = DEFAULT_GRACE;
    assert_eq!(grace.as_secs(), 60);
    let format: FormatVersion = WORKFLOW_FORMAT;
    assert_eq!(format.get(), 1);
    let table: &'static [LaterField] = LATER_FIELDS;
    assert!(!table.is_empty());

    let lookup: fn(&str) -> Option<&'static LaterField> = later_field;
    assert!(lookup("format").is_none());
    let schema: fn() -> schemars::Schema = workflow_schema;
    assert!(schema().as_object().is_some());
}

fn is_a_value_type<T: Send + Sync + Clone + Debug + PartialEq + Eq>() {}

fn is_copy<T: Copy>() {}

#[test]
fn case_03_every_type_is_a_value_that_threads_may_share() {
    is_a_value_type::<PoolName>();
    is_a_value_type::<ParamName>();
    is_a_value_type::<VarName>();
    is_a_value_type::<SecretName>();
    is_a_value_type::<ParamNameError>();
    is_a_value_type::<EnvNameError>();
    is_a_value_type::<ParamType>();
    is_a_value_type::<ParamValue>();
    is_a_value_type::<ParamValueError>();
    is_a_value_type::<ParamDef>();
    is_a_value_type::<Workflow>();
    is_a_value_type::<Schedule>();
    is_a_value_type::<Concurrency>();
    is_a_value_type::<OnOverlap>();
    is_a_value_type::<Defaults>();
    is_a_value_type::<Retries>();
    is_a_value_type::<Step>();
    is_a_value_type::<ResultCheck>();
    is_a_value_type::<Hook>();
    is_a_value_type::<Notify>();
    is_a_value_type::<NotifyMode>();
    is_a_value_type::<StepSettings>();
    is_a_value_type::<LaterPlace>();
    is_a_value_type::<LaterField>();

    is_copy::<ParamType>();
    is_copy::<OnOverlap>();
    is_copy::<NotifyMode>();
    is_copy::<Retries>();
    is_copy::<StepSettings>();
    is_copy::<LaterPlace>();
    is_copy::<LaterField>();
}
