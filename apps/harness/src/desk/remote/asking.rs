use harness_remote::seal::{Digits, PublicKey};
use harness_remote::wire::{DeviceKind, DeviceName};

use crate::desk::Desk;
use crate::link::beside::devices::{DeviceAnswer, DeviceQuestion};
use crate::store::now;
use crate::store::sharing::Device;

#[derive(Clone)]
pub struct Question {
    pub number: u64,
    pub key: PublicKey,
    pub name: DeviceName,
    pub kind: DeviceKind,
    pub digits: Digits,
}

impl Desk {
    pub(in crate::desk) fn device_question(&self) -> Option<DeviceQuestion> {
        self.remote
            .questions
            .first()
            .map(|question| DeviceQuestion {
                number: question.number,
                name: question.name.as_str().to_string(),
                digits: question.digits.to_string(),
            })
    }

    pub(in crate::desk) fn device_answered(&mut self, answer: &DeviceAnswer) {
        let mut questions = self.remote.questions.iter();
        let Some(at) = questions.position(|one| one.number == answer.question) else {
            return;
        };
        let question = self.remote.questions.remove(at);
        let Some(host) = &self.remote.host else {
            return;
        };
        if !answer.lets_in {
            host.turn_away(question.number);
            return;
        }
        if !host.let_in(question.number) {
            return;
        }
        let Some(file) = &mut self.remote.file else {
            return;
        };
        file.change(|sharing| {
            sharing.devices.retain(|device| device.key != question.key);
            sharing.devices.push(Device {
                key: question.key,
                name: question.name,
                kind: question.kind,
                sees_ours: answer.sees_ours,
                last_seen: now(),
            });
        });
    }
}
