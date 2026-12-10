use crate::{
    Attribute, Declarations, Error, GeneratorId, NodeData, NodeId, RecordKind, Result, SignalId,
    SignalKind, Value,
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ClockEdge {
    Posedge,
    Negedge,
    /// Any change in the full value of a bit signal, including X and Z transitions.
    Change,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DefaultClock {
    Generator(GeneratorId),
    Signal(SignalId, ClockEdge),
}

pub(crate) const KEY: &str = "vtr.default_clock";

impl DefaultClock {
    pub(crate) fn attribute(self, declarations: &mut Declarations) -> Result<Attribute> {
        let field = |key, value| Attribute { key, value };
        let fields = match self {
            Self::Generator(id) => {
                vec![field(declarations.intern("generator_id")?, Value::U32(id))]
            }
            Self::Signal(id, edge) => vec![
                field(declarations.intern("signal_id")?, Value::U32(id.0)),
                field(
                    declarations.intern("edge")?,
                    Value::Text(
                        match edge {
                            ClockEdge::Posedge => "posedge",
                            ClockEdge::Negedge => "negedge",
                            ClockEdge::Change => "change",
                        }
                        .into(),
                    ),
                ),
            ],
        };
        Ok(field(declarations.intern(KEY)?, Value::Map(fields)))
    }
}

impl Declarations {
    pub(crate) fn default_clock(&self, scope: NodeId) -> Result<Option<DefaultClock>> {
        let node = self
            .nodes
            .get(scope.0 as usize)
            .ok_or_else(|| Error::invalid("unknown scope"))?;
        if !matches!(node.data, NodeData::Scope { .. }) {
            return Err(Error::invalid("default clock requires a scope"));
        }
        for attr in &node.attributes {
            if self.string(attr.key)? == KEY {
                return self.decode_default_clock(&attr.value).map(Some);
            }
        }
        Ok(None)
    }

    pub(crate) fn decode_default_clock(&self, value: &Value) -> Result<DefaultClock> {
        let invalid = || Error::invalid("invalid vtr.default_clock");
        let Value::Map(fields) = self.resolve_value(value)? else {
            return Err(invalid());
        };
        let mut generator = None;
        let mut signal = None;
        let mut edge = None;
        for Attribute { key, value } in fields {
            match (self.string(*key)?, self.resolve_value(value)?) {
                ("generator_id", Value::U32(id)) => generator = Some(*id),
                ("signal_id", Value::U32(id)) => signal = Some(SignalId(*id)),
                ("edge", value) => {
                    let text = match value {
                        Value::Text(text) => text.as_str(),
                        Value::Str(id) => self.string(*id)?,
                        _ => return Err(invalid()),
                    };
                    edge = Some(match text {
                        "posedge" => ClockEdge::Posedge,
                        "negedge" => ClockEdge::Negedge,
                        "change" => ClockEdge::Change,
                        _ => return Err(invalid()),
                    });
                }
                _ => return Err(invalid()),
            }
        }
        match (fields.len(), generator, signal, edge) {
            (1, Some(id), None, None) if self.generators.get(id)?.kind == RecordKind::Clock => {
                Ok(DefaultClock::Generator(id))
            }
            (2, None, Some(id), Some(edge))
                if matches!(
                    self.signals.get(id.0 as usize),
                    Some(SignalKind::Bits { width, .. }) if edge == ClockEdge::Change || *width == 1
                ) =>
            {
                Ok(DefaultClock::Signal(id, edge))
            }
            _ => Err(invalid()),
        }
    }
}

impl crate::Reader {
    pub fn default_clock(&self, scope: NodeId) -> Result<Option<DefaultClock>> {
        self.declarations().default_clock(scope)
    }

    pub fn effective_clock(&self, generator: GeneratorId) -> Result<Option<DefaultClock>> {
        if let Some(clock) = self.clock_for(generator)? {
            return Ok(Some(DefaultClock::Generator(clock)));
        }
        let mut parent = self.node(NodeId(generator))?.parent;
        while let Some(scope) = parent {
            if let Some(clock) = self.default_clock(scope)? {
                return Ok(Some(clock));
            }
            parent = self.node(scope)?.parent;
        }
        Ok(None)
    }
}
