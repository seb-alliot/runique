use super::tracked::Snapshots;

/// What had another name before the migrations taken back, by the name it
/// has in the models: `now`, and `before` in the snapshots once they are
/// taken back.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NameBefore {
    pub(crate) now: String,
    pub(crate) before: String,
}

/// The same for a value of the enum `name`, which has the name of its type
/// in the models.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EnumValueBefore {
    pub(crate) name: String,
    pub(crate) value: NameBefore,
}

/// The names to give back to the models: without them, the next
/// `makemigrations` would take what was renamed for something new.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NamesBefore {
    pub(crate) tables: Vec<NameBefore>,
    /// Each with the name of its table in the models.
    pub(crate) columns: Vec<(String, NameBefore)>,
    pub(crate) values: Vec<EnumValueBefore>,
}

impl NamesBefore {
    pub(crate) fn is_empty(&self) -> bool {
        self.tables.is_empty() && self.columns.is_empty() && self.values.is_empty()
    }
}

/// `before` under the name it started with, when it is another one.
fn renamed(before: &str, started_as: Option<&String>) -> Option<NameBefore> {
    let now = started_as?;
    (now != before).then(|| NameBefore {
        now: now.clone(),
        before: before.to_string(),
    })
}

impl Snapshots {
    pub(crate) fn names_before(&self) -> NamesBefore {
        let mut names = NamesBefore::default();
        for table in &self.tables {
            let Some(started_as) = &table.started_as else {
                continue;
            };
            names
                .tables
                .extend(renamed(&table.schema.table_name, Some(started_as)));
            names.columns.extend(
                table
                    .columns
                    .iter()
                    .filter_map(|(before, now)| renamed(before, now.as_ref()))
                    .map(|name| (started_as.clone(), name)),
            );
        }
        for known in &self.enums {
            let Some(started_as) = &known.started_as else {
                continue;
            };
            // A value that was renamed keeps that word: it holds one only.
            for (before, now) in known.values.iter().chain(&known.merged) {
                if let Some(value) = renamed(before, now.as_ref())
                    && !names
                        .values
                        .iter()
                        .any(|held| held.name == *started_as && held.value.now == value.now)
                {
                    names.values.push(EnumValueBefore {
                        name: started_as.clone(),
                        value,
                    });
                }
            }
        }
        names
    }
}
