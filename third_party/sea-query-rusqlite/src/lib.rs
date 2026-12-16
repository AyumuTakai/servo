#![forbid(unsafe_code)]

pub use rusqlite;

use rusqlite::{
    Result, ToSql,
    types::{Assign, Null},
};
use sea_query::{OptionEnum, Value};
use sea_query::{QueryBuilder, query::*};

#[derive(Clone, Debug, PartialEq)]
pub struct RusqliteValue(pub sea_query::Value);
#[derive(Clone, Debug, PartialEq)]
pub struct RusqliteValues(pub Vec<RusqliteValue>);

impl RusqliteValues {
    pub fn as_params(&self) -> Vec<&dyn ToSql> {
        self.0
            .iter()
            .map(|x| {
                let y: &dyn ToSql = x;
                y
            })
            .collect()
    }
}

pub trait RusqliteBinder {
    fn build_rusqlite<T: QueryBuilder>(&self, query_builder: T) -> (String, RusqliteValues);
}

macro_rules! impl_rusqlite_binder {
    ($l:ident) => {
        impl RusqliteBinder for $l {
            fn build_rusqlite<T: QueryBuilder>(
                &self,
                query_builder: T,
            ) -> (String, RusqliteValues) {
                let (query, values) = self.build(query_builder);
                (
                    query,
                    RusqliteValues(values.into_iter().map(RusqliteValue).collect()),
                )
            }
        }
    };
}

impl_rusqlite_binder!(SelectStatement);
impl_rusqlite_binder!(UpdateStatement);
impl_rusqlite_binder!(InsertStatement);
impl_rusqlite_binder!(DeleteStatement);
impl_rusqlite_binder!(WithQuery);

impl ToSql for RusqliteValue {
    // 竟成OS のフォーク:rusqlite 0.44 の `ToSql`(`Assign` に書く形)に合わせた。
    fn to_sql(&self, a: Assign) -> Result<()> {
        macro_rules! opt_string_to_sql {
            ( $v: expr ) => {
                match $v {
                    Some(v) => v.to_sql(a),
                    None => Null.to_sql(a),
                }
            };
        }

        match &self.0 {
            Value::Bool(v) => v.to_sql(a),
            Value::TinyInt(v) => v.to_sql(a),
            Value::SmallInt(v) => v.to_sql(a),
            Value::Int(v) => v.to_sql(a),
            Value::BigInt(v) => v.to_sql(a),
            Value::TinyUnsigned(v) => v.to_sql(a),
            Value::SmallUnsigned(v) => v.to_sql(a),
            Value::Unsigned(v) => v.to_sql(a),
            Value::BigUnsigned(v) => v.to_sql(a),
            Value::Float(v) => v.to_sql(a),
            Value::Double(v) => v.to_sql(a),
            Value::String(v) => match v {
                Some(v) => v.as_str().to_sql(a),
                None => Null.to_sql(a),
            },
            Value::Enum(v) => match v {
                OptionEnum::Some(v) => v.value.as_ref().to_sql(a),
                OptionEnum::None(_) => Null.to_sql(a),
            },
            Value::Char(v) => opt_string_to_sql!(v.map(|v| v.to_string())),
            Value::Bytes(v) => match v {
                Some(v) => v.as_slice().to_sql(a),
                None => Null.to_sql(a),
            },
            #[cfg(feature = "with-chrono")]
            Value::ChronoDate(v) => v.to_sql(a),
            #[cfg(feature = "with-chrono")]
            Value::ChronoTime(v) => v.to_sql(a),
            #[cfg(feature = "with-chrono")]
            Value::ChronoDateTime(v) => v.to_sql(a),
            #[cfg(feature = "with-chrono")]
            Value::ChronoDateTimeUtc(v) => v.to_sql(a),
            #[cfg(feature = "with-chrono")]
            Value::ChronoDateTimeLocal(v) => v.to_sql(a),
            #[cfg(feature = "with-chrono")]
            Value::ChronoDateTimeWithTimeZone(v) => v.to_sql(a),
            #[cfg(feature = "with-time")]
            Value::TimeDate(v) => v.to_sql(a),
            #[cfg(feature = "with-time")]
            Value::TimeTime(v) => v.to_sql(a),
            #[cfg(feature = "with-time")]
            Value::TimeDateTime(v) => v.to_sql(a),
            #[cfg(feature = "with-time")]
            Value::TimeDateTimeWithTimeZone(v) => v.to_sql(a),
            #[cfg(feature = "with-jiff")]
            Value::JiffDate(v) => v.to_sql(a),
            #[cfg(feature = "with-jiff")]
            Value::JiffTime(v) => v.to_sql(a),
            #[cfg(feature = "with-jiff")]
            Value::JiffDateTime(v) => v.to_sql(a),
            #[cfg(feature = "with-jiff")]
            Value::JiffTimestamp(v) => v.to_sql(a),
            #[cfg(feature = "with-uuid")]
            Value::Uuid(v) => v.to_sql(a),
            #[cfg(feature = "with-json")]
            Value::Json(j) => {
                if cfg!(feature = "sea-orm") && j.is_some() && j.as_ref().unwrap().is_null() {
                    // rusqlite binds Json::Null as SQL NULL
                    // which is different from sqlx
                    return "null".to_sql(a);
                }
                match j {
                    Some(v) => v.as_ref().to_sql(a),
                    None => Null.to_sql(a),
                }
            }
            #[cfg(feature = "with-rust_decimal")]
            Value::Decimal(v) => opt_string_to_sql!(v.as_ref().map(|v| v.to_string())),
            #[cfg(feature = "with-bigdecimal")]
            Value::BigDecimal(v) => opt_string_to_sql!(v.as_ref().map(|v| v.to_string())),
            #[cfg(feature = "with-ipnetwork")]
            Value::IpNetwork(v) => opt_string_to_sql!(v.as_ref().map(|v| v.to_string())),
            #[cfg(feature = "with-mac_address")]
            Value::MacAddress(v) => opt_string_to_sql!(v.as_ref().map(|v| v.to_string())),
            #[cfg(feature = "postgres-array")]
            Value::Array(_, _) => {
                panic!("Rusqlite doesn't support Array arguments");
            }
            #[cfg(feature = "postgres-vector")]
            Value::Vector(_) => {
                panic!("Rusqlite doesn't support Vector arguments");
            }
        }
    }
}
