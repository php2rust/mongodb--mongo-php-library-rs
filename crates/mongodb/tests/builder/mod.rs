//! The tests of the aggregation builder. `oracle/builder_tests.php`
//! translates the generated tests of the operators.
//!
//! Upstream: none

mod accumulator;
mod builder_encoder_test;
mod encoder {
    mod output_window_encoder_test;
}
mod expression;
mod field_path_test;
mod fluent_pipeline_factory_test;
mod pipeline_test;
mod query;
mod recorded_test;
mod search;
mod stage;
mod support;
mod types {
    mod combined_field_query_test;
    mod output_window_test;
    mod query_object_test;
}
mod update;
mod variable_test;
