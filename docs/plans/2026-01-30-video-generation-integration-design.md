# Video Generation Integration Design

**Date:** 2026-01-30
**Status:** Approved
**Author:** Design Session

## Overview

Standalone video generation tool that consumes ideation output (`.ideation/output/ideas.yaml`) and generates videos using the ralph-heygen crate. This provides clean separation between content ideation and video production while enabling automated video generation workflows.

## Goals

1. Generate videos from image-based content ideas
2. Map avatar voice preferences to HeyGen/ElevenLabs voices
3. Track generation state for resumability
4. Handle errors gracefully (per-idea failures don't block batch)
5. Organize output in a clear directory structure

## Non-Goals

- Integration into the ideation CLI (keeping tools separate)
- Multi-image video support (one idea = one video from first image)
- Real-time progress UI (simple CLI output is sufficient)

## Tool Interface

**Name:** `content-video`
**Location:** `.video-gen/content-video` (Rust binary wrapper)
**Implementation:** Rust binary in `crates/content-video/`

### Commands

```bash
# Generate videos from latest ideas
./.video-gen/content-video generate

# Generate from specific archive
./.video-gen/content-video generate --archive 20260130-102000-myla-theme

# List what would be generated (dry run)
./.video-gen/content-video list

# Check status of generated videos
./.video-gen/content-video status
```

## Configuration

**File:** `.video-gen/config.yml`

```yaml
# Voice mapping: avatar voice ID → HeyGen voice ID
voice_mapping:
  myla_voice_id: "heygen_elevenlabs_voice_123"
  another_avatar: "heygen_elevenlabs_voice_456"

# Default video settings (can override per-idea)
defaults:
  orientation: "vertical"  # vertical, horizontal, square
  fit: "contain"           # contain, cover, crop

# Output organization
output:
  base_dir: ".video-gen/output"
  naming: "{run_id}/{idea_id}"

# Generation tracking
state_file: ".video-gen/state.jsonl"
```

**Environment variables** (reuses existing HeyGen setup):
```env
HEYGEN_API_KEY=your_key
HEYGEN_IMPORTED_ELEVENLABS_KEY_ID=your_elevenlabs_key_id
```

## Architecture

### Crate Structure

```
crates/content-video/
├── Cargo.toml
├── src/
│   ├── main.rs        # CLI + command routing
│   ├── config.rs      # Config parsing (voice_mapping, defaults)
│   ├── state.rs       # Event-sourced state tracking
│   ├── generator.rs   # Video generation orchestration
│   └── types.rs       # Idea YAML parsing types
```

### Dependencies

- `ralph-heygen` - Video generation API client
- `serde`, `serde_yaml` - YAML parsing
- `tokio` - Async runtime
- `clap` - CLI parsing
- `tracing` - Logging

## State Management

**State file:** `.video-gen/state.jsonl` (event-sourced)

Events:
```jsonl
{"event":"generation_started","idea_id":"trend-001-1738234800","timestamp":"2026-01-30T10:30:00Z"}
{"event":"video_created","idea_id":"trend-001-1738234800","video_id":"heygen_abc123","timestamp":"2026-01-30T10:30:15Z"}
{"event":"generation_completed","idea_id":"trend-001-1738234800","video_path":".video-gen/output/.../video.mp4","timestamp":"2026-01-30T10:35:00Z"}
{"event":"generation_failed","idea_id":"trend-002-1738234801","error":"Voice not found","timestamp":"2026-01-30T10:36:00Z"}
```

**State tracking enables:**
- Resume interrupted batch generations
- Skip already-generated videos
- Audit trail of generation history
- Failure analysis

## Generation Flow

```
1. Read ideas.yaml (from output/ or archive/)
2. Filter for ideas with image_files field
3. For each idea:
   a. Check state - skip if already completed
   b. Map avatar voice_id → HeyGen voice ID
   c. Build VideoGenerationParams:
      - script: idea.hook
      - voice_id: mapped HeyGen voice
      - image_path: idea.image_files[0] (first image only)
      - video_title: idea.title
      - orientation: idea.orientation OR config.defaults.orientation
      - fit: idea.fit OR config.defaults.fit
   d. Call ralph-heygen VideoGenerator.generate_video()
   e. Save video + thumbnail to output directory
   f. Record success/failure in state.jsonl
4. Print summary report
```

## Output Structure

```
.video-gen/
├── content-video           # Bash wrapper script
├── config.yml              # Configuration
├── state.jsonl             # Generation tracking
└── output/
    └── 20260130-102000/    # run_id from ideas.yaml
        ├── trend-001-1738234800/
        │   ├── video.mp4
        │   ├── thumbnail.jpg
        │   └── metadata.json
        └── story-002-1738234801/
            ├── video.mp4
            ├── thumbnail.jpg
            └── metadata.json
```

**metadata.json** (per video):
```json
{
  "idea_id": "trend-001-1738234800",
  "title": "Your niche isn't a genre - it's a perspective",
  "video_url": "https://heygen.com/...",
  "thumbnail_url": "https://heygen.com/...",
  "generated_at": "2026-01-30T10:35:00Z",
  "script": "Stop trying to be 'the melodic techno person.'...",
  "image_used": "./content-images/crowd-hands-01.jpg"
}
```

## Error Handling

**Per-idea failures:**
- Log error to state.jsonl with error message
- Continue to next idea (don't fail entire batch)
- Include in summary report

**Fatal errors:**
- Missing API key → fail fast with clear message
- Invalid config.yml → fail fast with validation error
- Missing ideas.yaml → fail fast with file path

**Graceful degradation:**
- Voice mapping not found → clear error, suggest adding to config
- Image file not found → skip idea, log error
- HeyGen API errors → retry once, then record failure

## Summary Output

```
=== Video Generation Complete ===
Run: 20260130-102000-myla-theme
Total ideas: 5
Generated: 3 videos
Skipped: 1 (no images)
Failed: 1 (voice not found: myla_voice_id)

Output: .video-gen/output/20260130-102000/
```

## Testing Strategy

### Phase 1: Validate ralph-heygen module

The HeyGen module is untested, so validate first:

```bash
# Test voice listing
cargo run --example list_voices

# Test single video generation
cargo run --example generate_video ./test.jpg voice_id "Test script" "Test" vertical contain
```

### Phase 2: Integration testing

1. Create minimal test ideas.yaml with 1 image-based idea
2. Test full flow: YAML parsing → voice mapping → video generation → output
3. Validate error cases: missing voice, bad image path, API failures

### Phase 3: End-to-end testing

1. Run ideation with images: `.ideation/ideate run-with-images ./test-images`
2. Generate videos: `.video-gen/content-video generate`
3. Verify output structure and metadata
4. Test resume: kill mid-generation, verify resume skips completed

## Implementation Plan

1. **Test ralph-heygen module** (validate examples work)
2. **Create content-video crate** (Cargo.toml + basic structure)
3. **Implement YAML parsing** (types.rs - parse ideas.yaml)
4. **Implement config parsing** (config.rs - voice mapping + defaults)
5. **Implement state tracking** (state.rs - event-sourced JSONL)
6. **Implement generation orchestration** (generator.rs - main loop)
7. **Implement CLI** (main.rs - commands + output)
8. **Create wrapper script** (.video-gen/content-video)
9. **Integration testing** (end-to-end with real ideas)
10. **Documentation** (README + usage examples)

## Risks & Mitigations

| Risk | Mitigation |
|------|------------|
| HeyGen API failures | State tracking enables resume; per-idea error handling |
| Rate limiting | Add delays between generations if needed |
| Cost control | Dry-run mode (`list` command) to preview before generating |
| Voice mapping confusion | Clear error messages with config file path |
| Large batch failures | Continue on per-idea errors; summary report shows what failed |

## Future Enhancements (Out of Scope)

- Multi-image video support (sequenced scenes)
- Video editing (trim, transitions, overlays)
- Batch voice mapping UI (interactive setup)
- Progress bar for long generations
- Webhook notifications on completion
- Integration with video hosting platforms
