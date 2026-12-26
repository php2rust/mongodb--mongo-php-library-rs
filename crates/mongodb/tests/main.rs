//! Tests of php2rs-mongodb-mongodb: the upstream tests, ported. One binary;
//! each `tests/*.rs` file is a module.
//!
//! Upstream: none

#![allow(
    clippy::absolute_paths,
    clippy::approx_constant,
    clippy::disallowed_names,
    clippy::doc_markdown,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::wildcard_imports,
    non_snake_case,
    reason = "test code: PHPUnit's test names and values (3.14, foo), file names with underscores, full paths of items that one test uses, and a panic is a test failure"
)]

mod builder;
mod client_functional_test;
mod client_test;
mod collection {
    mod builder_collection_functional_test;
    mod codec_collection_functional_test;
    mod collection_functional_test;
}
mod database {
    mod collection_management_functional_test;
    mod database_functional_test;
}
mod documentation_examples_test;
mod exception {
    mod exceptions_test;
}
mod examples_test;
mod fixtures;
mod functions_test;
mod gridfs {
    mod bucket_functional_test;
    mod fixture;
    mod readable_stream_functional_test;
    mod recorded_test;
    mod stream_wrapper_functional_test;
    mod writable_stream_functional_test;
}
mod model {
    mod auto_encryption_options_test;
    mod bson_array_test;
    mod bson_document_test;
    mod bson_iterator_test;
    mod caching_iterator_functional_test;
    mod caching_iterator_test;
    mod callback_iterator_test;
    mod change_stream_iterator_test;
    mod codec_cursor_functional_test;
    mod collection_info_test;
    mod database_info_test;
    mod driver_options_test;
    mod index_info_functional_test;
    mod index_info_test;
    mod index_input_test;
    mod search_index_input_test;
}
mod operation {
    mod aggregate_functional_test;
    mod aggregate_test;
    mod bulk_write_functional_test;
    mod bulk_write_test;
    mod count_documents_functional_test;
    mod count_documents_test;
    mod count_functional_test;
    mod count_test;
    mod create_collection_functional_test;
    mod create_collection_test;
    mod create_indexes_functional_test;
    mod create_indexes_test;
    mod database_command_functional_test;
    mod database_command_test;
    mod delete_functional_test;
    mod delete_test;
    mod distinct_functional_test;
    mod distinct_test;
    mod drop_collection_functional_test;
    mod drop_collection_test;
    mod drop_database_functional_test;
    mod drop_database_test;
    mod drop_indexes_functional_test;
    mod drop_indexes_test;
    mod encrypted_collection_test;
    mod estimated_document_count_test;
    mod explain_functional_test;
    mod explain_test;
    mod find_and_modify_functional_test;
    mod find_and_modify_test;
    mod find_functional_test;
    mod find_one_and_delete_test;
    mod find_one_and_replace_functional_test;
    mod find_one_and_replace_test;
    mod find_one_and_update_test;
    mod find_one_functional_test;
    mod find_test;
    mod insert_many_functional_test;
    mod insert_many_test;
    mod insert_one_functional_test;
    mod insert_one_test;
    mod list_collection_names_functional_test;
    mod list_collections_functional_test;
    mod list_database_names_functional_test;
    mod list_databases_functional_test;
    mod list_indexes_functional_test;
    mod list_indexes_test;
    mod modify_collection_functional_test;
    mod modify_collection_test;
    mod rename_collection_functional_test;
    mod rename_collection_test;
    mod replace_one_functional_test;
    mod replace_one_test;
    mod search_indexes_test;
    mod update_functional_test;
    mod update_many_test;
    mod update_one_test;
    mod update_test;
    mod watch_functional_test;
    mod watch_test;
}
mod overrides_test;
mod psr_log_adapter_test;
mod spec {
    mod crud_prose_test;
    mod primary_step_down_spec_test;
    mod retry_prose_test;
}
mod support;
