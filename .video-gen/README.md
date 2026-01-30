# Video Generation Tool

Generate videos from content ideation output using HeyGen API.

## Prerequisites

1. **HeyGen API Access**
add to `.env`
   ```bash
   HEYGEN_API_KEY="your_key"
   HEYGEN_IMPORTED_ELEVENLABS_KEY_ID="your_elevenlabs_key_id"
   ```

2. **Build the binary**
   ```bash
   cargo build --release -p content-video
   ```

3. **Create config file**
   ```bash
   cp .video-gen/config.example.yml .video-gen/config.yml
   ```

4. **Get HeyGen voice IDs**
   ```bash
   cargo run --example list_voices -p ralph-heygen
   ```

   Find your voice IDs and add to `.video-gen/config.yml`:
   ```yaml
   voice_mapping:
     myla_voice_id: "heygen_voice_abc123"
   ```

## Usage

### Generate Videos

Generate videos from latest ideation output:

```bash
./.video-gen/content-video generate
```

Generate from archived run:

```bash
./.video-gen/content-video generate --archive 20260130-102000-myla-theme
```

### Preview (Dry Run)

See what would be generated without making API calls:

```bash
./.video-gen/content-video list
./.video-gen/content-video list --archive 20260130-102000-myla-theme
```

### Check Status

View generation history:

```bash
./.video-gen/content-video status
```

## How It Works

1. **Reads ideas.yaml** from `.ideation/output/` or archive
2. **Filters for image-based ideas** (skips text-only)
3. **Maps voice IDs** from avatar.yaml via config.yml
4. **Generates videos** using ralph-heygen + HeyGen API
5. **Saves output** to `.video-gen/output/{run_id}/{idea_id}/`
6. **Tracks state** in `.video-gen/state.jsonl` for resumability

## Output Structure

```
.video-gen/output/
└── 20260130-102000/              # run_id
    ├── trend-001-1738234800/
    │   ├── video.mp4
    │   ├── thumbnail.jpg
    │   └── metadata.json
    └── trend-002-1738234801/
        ├── video.mp4
        ├── thumbnail.jpg
        └── metadata.json
```

## Resumability

If generation is interrupted:

```bash
# Just re-run generate
./.video-gen/content-video generate
```

The tool automatically skips already-completed videos using the state file.

## Error Handling

- **Per-idea failures:** Logged to state.jsonl, doesn't stop batch
- **Missing voice mapping:** Clear error with config file path
- **Missing images:** Skipped with warning
- **API errors:** Logged, continues to next idea

## Configuration

Edit `.video-gen/config.yml`:

```yaml
voice_mapping:
  avatar_voice_id: "heygen_voice_id"

defaults:
  orientation: "vertical"  # vertical, horizontal, square
  fit: "contain"           # contain, cover, crop

output:
  base_dir: ".video-gen/output"

state_file: ".video-gen/state.jsonl"
```

## Troubleshooting

**"Voice mapping not found"**
- Check avatar.yaml has `voice.voice_id` field
- Add mapping to `.video-gen/config.yml`

**"Ideas file not found"**
- Run ideation first: `.ideation/ideate run-with-images`
- Or specify archive: `--archive <name>`

**"Image not found"**
- Verify image paths in ideas.yaml are absolute or relative to repo root
- Check images weren't deleted after ideation

**API errors**
- Verify HEYGEN_API_KEY is set
- Check HEYGEN_IMPORTED_ELEVENLABS_KEY_ID is correct
- Run list_voices example to test connection

## Development

Run tests:
```bash
cargo test -p content-video
```

Run with debug logging:
```bash
RUST_LOG=debug ./.video-gen/content-video generate
```
