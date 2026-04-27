// This file seems to contain only a test that is currently broken.
// Removing unused imports to satisfy compiler.

    #[test]
    fn test_lattice_telemetry_flush() -> Result<(), Box<dyn std::error::Error>> {
        let path = "lattice_test.jsonl";
        let mut recorder = LatticeTelemetryRecorder::new(path)?;


        let transition = LatticeTransition {
            t: 0.0,
            lattice_id: 1,
            needs: LatticeNeeds::default(),
            environment: LatticeEnvironment::default(),
            action: LatticeAction::Expand,
            result: LatticeResult::GrowthSuccess { cells_grown: 1 },
            reward_event: cuii3d_common::lattice::LatticeRewardEvent::CrystalGrown,
            reward: 25.0,
        };

        recorder.record(transition);
        recorder.flush()?;


        let content = fs::read_to_string(path)?;
        assert!(content.contains("\"lattice_id\":1"));
        assert!(content.contains("\"reward\":25.0"));


        fs::remove_file(path)?;
        Ok(())
    }

// Rust guideline compliant 2026-02-21
