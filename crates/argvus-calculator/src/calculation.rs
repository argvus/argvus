//! Evaluation shared by both interfaces.
use crate::{
  conversion,
  engine::{self, Angle, Error, format_result},
  financial,
  preferences::{Preferences, Profile},
  programming,
};

pub(crate) fn evaluate(
  expression: &str,
  fields: &[String; 3],
  preferences: &Preferences,
) -> Result<String, Error> {
  match preferences.profile {
    Profile::Basic | Profile::Scientific => engine::evaluate(
      expression,
      if preferences.radians {
        Angle::Radians
      } else {
        Angle::Degrees
      },
    )
    .map(format_result),
    Profile::Programming => programming::evaluate(expression, preferences.programming),
    Profile::Financial => {
      let operation = preferences.financial;
      let parse = |index: usize| engine::evaluate(&fields[index], Angle::Degrees);
      engine::evaluate(expression, Angle::Degrees).and_then(|principal| {
        let rate = parse(0)?;
        let periods = if operation == financial::Operation::Change {
          1.0
        } else {
          parse(1)?
        };
        let payment =
          if [financial::Operation::Present, financial::Operation::Future].contains(&operation) {
            parse(2)?
          } else {
            0.0
          };
        financial::calculate(operation, principal, rate, periods, payment).map(format_result)
      })
    }
    Profile::Conversion => engine::evaluate(expression, Angle::Degrees)
      .and_then(|value| {
        conversion::calculate(
          value,
          preferences.category,
          preferences.from,
          preferences.to,
        )
      })
      .map(format_result),
  }
}

pub(crate) fn error_key(error: Error) -> &'static str {
  match error {
    Error::Syntax => "error.syntax",
    Error::Domain => "error.domain",
    Error::Limit => "error.limit",
  }
}
