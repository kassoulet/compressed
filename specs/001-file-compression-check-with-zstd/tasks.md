# Tasks: File Compression Checker

**Input**: Design documents from `/specs/001-file-compression-check-with-zstd/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: The feature specification includes testing requirements with minimum 90% code coverage.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Rust project**: `src/`, `tests/`, `Cargo.toml` at repository root
- **Project structure**: Based on implementation plan with analyzer/detector/utils modules

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [ ] T001 Create Rust project structure with Cargo.toml
- [ ] T002 [P] Add dependencies to Cargo.toml (zstd, clap, console utilities)
- [ ] T003 [P] Configure linting (clippy) and formatting (rustfmt) tools
- [ ] T004 Create initial directory structure per implementation plan

---
## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T005 Create core entity definitions in src/lib.rs (FileAnalysis, FileSample, CompressionResult)
- [ ] T006 [P] Implement basic file I/O utilities in src/utils/io.rs
- [ ] T007 [P] Set up CLI argument parsing with clap in src/main.rs
- [ ] T008 Create project configuration and error handling framework
- [ ] T009 Configure test framework and coverage tools

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---
## Phase 3: User Story 1 - Check File Compressibility (Priority: P1) 🎯 MVP

**Goal**: Implement ability to analyze a file's compressibility using zstd compression at multiple levels

**Independent Test**: Run the tool on various file types and verify compressibility assessment is provided within expected time limits

### Tests for User Story 1 ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [ ] T010 [P] [US1] Unit test for compression analysis in tests/unit/analyzer/compression_test.rs
- [ ] T011 [P] [US1] Unit test for sampling logic in tests/unit/analyzer/sampling_test.rs
- [ ] T012 [US1] Integration test for complete analysis workflow in tests/integration/us1_workflow_test.rs

### Implementation for User Story 1

- [ ] T013 [P] [US1] Implement file sampling logic in src/analyzer/sampling.rs
- [ ] T014 [P] [US1] Implement zstd compression testing in src/analyzer/compression.rs
- [ ] T015 [US1] Create FileAnalysis entity methods in src/lib.rs
- [ ] T016 [US1] Implement core analysis service in src/analyzer/mod.rs
- [ ] T017 [US1] Add performance validation to ensure <10s analysis for 1GB files
- [ ] T018 [US1] Connect CLI interface to analysis service in src/main.rs

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently

---
## Phase 4: User Story 2 - Calculate File Entropy (Priority: P1)

**Goal**: Implement entropy calculation to provide quantitative measure of file compressibility (0-8 bits/byte)

**Independent Test**: Calculate entropy on files with known characteristics and verify values are within expected ranges (0-8 bits/byte)

### Tests for User Story 2 ⚠️

- [ ] T019 [P] [US2] Unit test for entropy calculation with known inputs in tests/unit/analyzer/entropy_test.rs
- [ ] T020 [P] [US2] Test zero entropy case (repetitive data) in tests/unit/analyzer/entropy_test.rs
- [ ] T021 [P] [US2] Test high entropy case (random data) in tests/unit/analyzer/entropy_test.rs
- [ ] T022 [US2] Integration test for entropy with compressibility analysis in tests/integration/us2_workflow_test.rs

### Implementation for User Story 2

- [ ] T023 [P] [US2] Implement Shannon entropy calculation algorithm in src/analyzer/entropy.rs
- [ ] T024 [US2] Add entropy calculation to FileAnalysis entity in src/lib.rs
- [ ] T025 [US2] Integrate entropy calculation with analysis service in src/analyzer/mod.rs
- [ ] T026 [US2] Update CLI output to include entropy value in src/main.rs
- [ ] T027 [US2] Validate entropy output range (0.0-8.0) in tests/unit/analyzer/entropy_test.rs

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently

---
## Phase 5: User Story 3 - Detect Known Compression Algorithms (Priority: P2)

**Goal**: Implement detection of known compression formats (gzip, zip, bz2, xz) with optional analysis flag

**Independent Test**: Provide files compressed with different algorithms (gzip, zip, etc.) and verify tool correctly identifies them

### Tests for User Story 3 ⚠️

- [ ] T028 [P] [US3] Unit test for gzip signature detection in tests/unit/detector/signatures_test.rs
- [ ] T029 [P] [US3] Unit test for zip signature detection in tests/unit/detector/signatures_test.rs
- [ ] T030 [P] [US3] Unit test for bz2 and xz signature detection in tests/unit/detector/signatures_test.rs
- [ ] T031 [US3] Integration test for compression detection workflow in tests/integration/us3_workflow_test.rs

### Implementation for User Story 3

- [ ] T032 [P] [US3] Define CompressionFormat enum in src/lib.rs
- [ ] T033 [P] [US3] Implement signature detection logic in src/detector/signatures.rs
- [ ] T034 [US3] Create detector module in src/detector/mod.rs
- [ ] T035 [US3] Integrate detector with analysis service in src/analyzer/mod.rs
- [ ] T036 [US3] Add --detect-compression CLI option in src/main.rs
- [ ] T037 [US3] Update output to include detected format in results

**Checkpoint**: All user stories should now be independently functional

---
## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [x] T038 [P] Implement progress indicators for long-running operations in src/utils/mod.rs
- [x] T039 Create comprehensive help text with examples in src/main.rs
- [x] T040 [P] Add proper exit codes (0=success, 1=general error, 2=usage error, 3=file error)
- [x] T041 Implement boundary condition handling (files <10MB) per spec in src/analyzer/sampling.rs
- [x] T042 [P] Add error handling for unreadable files with specific messages to stderr
- [x] T043 Add JSON output format option (--json flag) to CLI in src/main.rs
- [x] T044 Validate memory usage stays under 200MB regardless of file size
- [x] T045 Run comprehensive tests to ensure 90%+ code coverage with cargo-tarpaulin
- [x] T046 [P] Create GitHub Actions workflows for CI/CD in .github/workflows/

## Phase 7: Additional Features

**Purpose**: Additional features beyond the original scope

- [x] T047 [P] Update CLI to accept multiple file paths as arguments in src/main.rs
- [x] T048 [P] Modify output format to display results on single line per file in src/main.rs
- [x] T049 Update documentation (README.md) to reflect multiple file handling capability
- [x] T050 Update specification to reflect new features and mark status as 'Implemented'

---
## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - User stories can then proceed in parallel (if staffed)
  - Or sequentially in priority order (P1 → P2 → P3)
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P1)**: Can start after Foundational (Phase 2) - May integrate with US1 but should be independently testable
- **User Story 3 (P2)**: Can start after Foundational (Phase 2) - May integrate with US1/US2 but should be independently testable

### Within Each User Story

- Tests (if included) MUST be written and FAIL before implementation
- Models before services
- Services before endpoints
- Core implementation before integration
- Story complete before moving to next priority

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- All Foundational tasks marked [P] can run in parallel (within Phase 2)
- Once Foundational phase completes, all user stories can start in parallel (if team capacity allows)
- All tests for a user story marked [P] can run in parallel
- Models within a story marked [P] can run in parallel
- Different user stories can be worked on in parallel by different team members

---
## Parallel Example: User Story 1

```bash
# Launch all tests for User Story 1 together:
Task: "Unit test for compression analysis in tests/unit/analyzer/compression_test.rs"
Task: "Unit test for sampling logic in tests/unit/analyzer/sampling_test.rs"

# Launch all implementation components for User Story 1 together:
Task: "Implement file sampling logic in src/analyzer/sampling.rs"
Task: "Implement zstd compression testing in src/analyzer/compression.rs"
```

---
## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently
5. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (MVP!)
3. Add User Story 2 → Test independently → Deploy/Demo
4. Add User Story 3 → Test independently → Deploy/Demo
5. Each story adds value without breaking previous stories

### Parallel Team Strategy

With multiple developers:

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1
   - Developer B: User Story 2
   - Developer C: User Story 3
3. Stories complete and integrate independently

---
## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Verify tests fail before implementing
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence