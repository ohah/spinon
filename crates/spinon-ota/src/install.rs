//! 승인된 후보가 현재 버전을 대체할 수 있을 때만 저장 순번을 올린다.
use crate::release::{Release, Signed};
use crate::{Error, Recovery, Result, storage};
use spinon_graph::Snapshot;
use std::path::Path;

fn unexpired(release: &Release, now: u64) -> Result<()> {
    if release.rollback_expires_at <= now {
        return Err(Error::Expired);
    }
    Ok(())
}

impl Recovery {
    /// 한 시각을 고정해 설치한다. 실제 경과 시간을 반영하려면 [Self::install_with_clock]을 쓴다.
    pub fn install(&mut self, directory: &Path, now: u64) -> Result<()> {
        self.install_with_clock(directory, || Ok(now))
    }

    /// 현재 Unix 초를 읽어 저장 중에도 만료를 확인한다. 시계는 저장소를 수정하지 않아야 한다.
    pub fn install_with_clock(
        &mut self,
        directory: &Path,
        mut now: impl FnMut() -> Result<u64>,
    ) -> Result<()> {
        self.installable()?;
        let signed = storage::signed(directory)?;
        let release = signed.verify(&self.config)?;
        self.check_candidate(&release, now()?)?;
        if let Some(active) = &self.state.active {
            self.store.snapshot(&self.config, active)?;
        }
        let (body, snapshot) =
            storage::load(directory, &self.config.host, Some(&release.graph_sha256))?;
        self.activate(signed, &release, &body, snapshot, now)
    }

    pub(super) fn installable(&self) -> Result<()> {
        if self.builtin_only {
            return Err(Error::State);
        }
        if self.running.is_some() || self.state.starting || self.state.trial {
            return Err(Error::Busy);
        }
        Ok(())
    }

    pub(super) fn check_candidate(&self, release: &Release, now: u64) -> Result<()> {
        self.installable()?;
        if release.sequence <= self.state.high_water
            || self.state.blocked.contains(&release.snapshot_id)
        {
            return Err(Error::Replay);
        }
        unexpired(release, now)?;
        if self.state.blocked.len() >= 256 {
            return Err(Error::State);
        }
        let base = match &self.state.active {
            Some(active) => {
                let previous = active.verify(&self.config)?;
                if previous.snapshot_id == release.snapshot_id {
                    return Err(Error::Replay);
                }
                previous.graph_sha256
            }
            None => self.builtin_hash.clone(),
        };
        if release.base_sha256 != base || release.snapshot_id == self.builtin_id {
            return Err(Error::Incompatible);
        }
        Ok(())
    }

    pub(super) fn activate(
        &mut self,
        signed: Signed,
        release: &Release,
        body: &[u8],
        snapshot: Snapshot,
        mut clock: impl FnMut() -> Result<u64>,
    ) -> Result<()> {
        self.check_candidate(release, clock()?)?;
        if snapshot.id() != release.snapshot_id || snapshot.entry(&self.config.feature).is_none() {
            return Err(Error::Incompatible);
        }
        let mut next = self.state.clone();
        next.previous = next.active.replace(signed);
        next.trial = true;
        next.high_water = release.sequence;
        self.store.require_current(&self.state)?;
        self.store
            .stage(&snapshot, body, &next, self.staging_limit, || {
                unexpired(release, clock()?)
            })?;
        drop(snapshot);
        self.store
            .snapshot(&self.config, next.active.as_ref().ok_or(Error::State)?)?;
        self.check_candidate(release, clock()?)?;
        // 시각 조회 뒤에 잠금과 기존 레코드도 대조한다. 교체가 끝나야 메모리에 반영한다.
        self.store
            .save_install(&self.state, &next, || unexpired(release, clock()?))?;
        self.state = next;
        Ok(())
    }
}
