use super::check::{Answer, Described};
use super::{Range, Topic, reach};

impl Topic {
    fn describe(&mut self, described: Described) {
        self.title = described.title;
        self.mention = described.mention;
        self.is_finished = described.is_finished;
        self.builds_on = described.needs;
        self.text = described.text;
    }

    fn cover(&mut self, from: u64, to: u64, reach: u64) {
        match self.ranges.last_mut() {
            Some(last) if last.to == reach => last.to = to,
            _ => self.ranges.push(Range { from, to }),
        }
    }
}

fn blank(number: u32) -> Topic {
    Topic {
        number,
        title: String::new(),
        mention: String::new(),
        is_finished: false,
        builds_on: Vec::new(),
        text: String::new(),
        ranges: Vec::new(),
    }
}

fn numbered(topics: &mut Vec<Topic>, number: u32) -> &mut Topic {
    let at = topics.iter().position(|topic| topic.number == number);
    let at = at.unwrap_or_else(|| {
        topics.push(blank(number));
        topics.len() - 1
    });

    &mut topics[at]
}

pub fn merge(topics: &mut Vec<Topic>, positions: &[u64], answer: Answer) {
    let Answer {
        segments,
        topics: described,
    } = answer;
    let mut reach = reach(topics);

    for topic in described {
        numbered(topics, topic.number).describe(topic);
    }

    for (at, segment) in segments.iter().enumerate() {
        let next = segments.get(at + 1).map(|next| next.from);
        let end = next.map_or(positions.len(), |next| {
            positions.partition_point(|position| *position < next)
        });
        let to = positions[..end].last().copied().unwrap_or(segment.from);

        numbered(topics, segment.topic).cover(segment.from, to, reach);
        reach = to;
    }
}
