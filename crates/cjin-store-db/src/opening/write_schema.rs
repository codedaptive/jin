use super::{schema::schema, schema_versions::VERSION};
use ccsrv_db::persistence_kit::SchemaDeclaration;
use ccsrv_db::OpenMode;

pub fn write_schema() -> SchemaDeclaration {
    schema(OpenMode::Write, VERSION)
}
