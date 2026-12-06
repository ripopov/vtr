//! VTR: typed simulation records, waveforms, hierarchy, and relations.

pub mod activity;
pub mod arguments;
pub mod attributes;
mod block;
pub mod census;
pub mod codec;
mod default_clock;
pub use default_clock::{ClockEdge, DefaultClock};
pub mod declarations;
pub mod error;
pub mod framing;
pub mod hierarchy;
pub mod recording;
pub mod records;
pub mod schema;
pub mod signal;
pub mod trace;
pub mod transactions;
pub mod varint;
mod wire;
mod xform;

pub use attributes::{Attribute, Attributes, Value, ValueId};
pub use census::{Census, Contributions, ScopeSizes};
pub use codec::{Codec, Compression};
pub use declarations::{Declarations, Metadata, Node, NodeData};
pub use error::{Error, Result};
pub use framing::{Completion, Fingerprint, RecordingId, recover};
pub use hierarchy::{Direction, NodeId, ScopeType, SignalId, SignalKind, VarType};
pub use recording::{
    ActiveRecord, BufferOptions, ClockSource, CrashState, DatatypeOptions, EncodingOptions, Ending,
    ExecutionMode, Keyspace, Logger, OwnerRef, PayloadType, Producer, ProducerId, QueueStats,
    Recorder, Sealer, SignalUpdate, Source, SourceOptions, Stage, Status, Tracker,
    TrackerDiagnostic, Transaction, Writer, WriterOptions, WriterStats, ending,
};
pub use records::{GeneratorId, RecordId, RecordKind, RecordQuery, SpanKind};
pub use schema::{Payload, PayloadReader, TypeId, Types};
pub use signal::{Logic, LogicStates, OwnedSignalValue, SignalValue};
pub use trace::{
    Blackout, FormatLocale, PayloadView, ReadOptions, Reader, Record, RecordSummary, TimeWindow,
};
pub use transactions::{Relation, TransactionQuery};

pub mod logging;
