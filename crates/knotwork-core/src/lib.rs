//! knotwork-core: a small node-graph engine for visual programming.
//!
//! Components describe themselves ([`ComponentSpec`]), live in a [`Catalog`] that can be
//! searched by task, and run over [`Tree`]s of [`Value`]s with list matching.

pub mod catalog;
pub mod component;
pub mod eval;
pub mod graph;
pub mod report;
pub mod tree;
pub mod value;

pub use catalog::{Catalog, SearchHit};
pub use component::{
    Access, BranchFnComponent, Component, ComponentError, ComponentSpec, ComputeResult,
    FnComponent, PortSpec, TreeFnComponent,
};
pub use eval::{EvalError, Evaluation, apply, evaluate};
pub use graph::{GraphFile, NodeDef, WireDef};
pub use tree::{Path, Tree};
pub use value::{Csg, CurveData, Point3, SurfaceData, Value, ValueType};
