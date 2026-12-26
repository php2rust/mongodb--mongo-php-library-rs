//! Upstream: mongodb/mongodb tests/Builder/Stage/RankFusionStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::rank_fusion(
            object(php_array![
                "pipelines" => object(php_array![
                    "searchPlot" => Pipeline::new(&php_array![stage::search(
                        search::text(
                            "plot",
                            "space",
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                        )?,
                        "default",
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?])?,
                    "searchGenre" => Pipeline::new(&php_array![stage::search(
                        search::text(
                            "genres",
                            "adventure",
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                        )?,
                        "default",
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?])?,
                ]),
            ]),
            object(php_array![
                "weights" => object(php_array!["searchPlot" => 0.6, "searchGenre" => 0.4]),
            ]),
            true,
        )?,
        stage::add_fields(
            php_array!["scoreDetails" => php_array!["$meta" => "searchScoreDetails"]]
        )?,
    ])?;
    assert_same_pipeline("stage", "RankFusionExample", &pipeline)
}
