use super::*;

impl Collector {
    pub(crate) async fn process_cycle(self: &Arc<Self>) {
        let mut processes = match blocking(collect_processes).await {
            Ok(processes) => processes,
            Err(error) => {
                self.set_health_error("process", &error, COVERAGE_PROCESS);
                return;
            }
        };
        let mut degraded_reason: Option<String> = None;

        let mut new_candidates: Vec<usize> = Vec::new();
        for (index, process) in processes.iter().enumerate() {
            match self.storage.process_known(&process.identity) {
                Ok(known) => {
                    if !known
                        && (high_interest_process(&process.name)
                            || process.path_scope.is_user_writable())
                    {
                        new_candidates.push(index);
                    }
                }
                Err(error) => {
                    self.set_health_error("process", &error, COVERAGE_PROCESS);
                    return;
                }
            }
        }

        if !new_candidates.is_empty() {
            let pids: Vec<u32> = new_candidates
                .iter()
                .map(|index| processes[*index].pid)
                .take(100)
                .collect();
            match blocking(move || collect_command_lines(&pids)).await {
                Ok(command_lines) => {
                    for process in &mut processes {
                        if let Some(command) = command_lines.get(&process.pid) {
                            process.command_line = Some(command.clone());
                        }
                    }
                }
                Err(error) => {
                    degraded_reason = Some(format!("command line adapter: {error}"));
                }
            }

            let signature_targets: Vec<(usize, String)> = new_candidates
                .iter()
                .filter_map(|index| {
                    let process = &processes[*index];
                    if process.path_scope.is_user_writable() || high_interest_process(&process.name)
                    {
                        process.image_path.clone().map(|path| (*index, path))
                    } else {
                        None
                    }
                })
                .take(15)
                .collect();
            if !signature_targets.is_empty() {
                let results = blocking(move || {
                    Ok(signature_targets
                        .into_iter()
                        .map(|(index, path)| (index, verify_signature(Path::new(&path))))
                        .collect::<Vec<_>>())
                })
                .await;
                if let Ok(results) = results {
                    for (index, signature) in results {
                        processes[index].signature = signature;
                    }
                }
            }

            let hash_targets: Vec<(usize, String)> = new_candidates
                .iter()
                .filter_map(|index| {
                    let process = &processes[*index];
                    if process.path_scope.is_user_writable()
                        && !process.signature.status.is_trustworthy()
                    {
                        process.image_path.clone().map(|path| (*index, path))
                    } else {
                        None
                    }
                })
                .take(5)
                .collect();
            if !hash_targets.is_empty() {
                let hashes = blocking(move || {
                    Ok(hash_targets
                        .into_iter()
                        .map(|(index, path)| (index, sha256_file(Path::new(&path)).ok()))
                        .collect::<Vec<_>>())
                })
                .await;
                if let Ok(hashes) = hashes {
                    for (index, hash) in hashes {
                        processes[index].sha256 = hash;
                    }
                }
            }
        }

        for process in &processes {
            match self.storage.upsert_process(process, &self.boot_id, true) {
                Ok(Some(fact)) => self.emit(fact),
                Ok(None) => {}
                Err(error) => {
                    self.set_health_error("process", &error, COVERAGE_PROCESS);
                    return;
                }
            }
        }
        *self.process_cache.write() = processes;
        let _ = self.storage.mark_health(
            "process",
            if degraded_reason.is_some() {
                HealthState::Degraded
            } else {
                HealthState::Healthy
            },
            degraded_reason.as_deref(),
            COVERAGE_PROCESS,
        );
    }

    pub(crate) async fn network_cycle(self: &Arc<Self>) {
        let processes: Vec<ProcessInfo> = self.process_cache.read().clone();
        if processes.is_empty() {
            return;
        }
        match blocking(move || collect_network(&processes)).await {
            Ok(connections) => {
                for connection in &connections {
                    match self.storage.upsert_network(connection, &self.boot_id, true) {
                        Ok(Some(fact)) => self.emit(fact),
                        Ok(None) => {}
                        Err(error) => {
                            self.set_health_error("network", &error, COVERAGE_NETWORK);
                            return;
                        }
                    }
                }
                let _ = self.storage.mark_health(
                    "network",
                    HealthState::Healthy,
                    None,
                    COVERAGE_NETWORK,
                );
            }
            Err(error) => self.set_health_error("network", &error, COVERAGE_NETWORK),
        }
    }
}
