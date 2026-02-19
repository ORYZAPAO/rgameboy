# rgameboy - Game Boy (DMG) エミュレータ Phase 1 実装まとめ

## プロジェクト概要

RustとSDL2を使用したGame Boy (DMG) エミュレータ。Phase 1としてCPU命令の完全実装と基本的なタイル描画を実装した。

## ディレクトリ構成

```
rgameboy/
├── Cargo.toml            # sdl2 = "0.37"
└── src/
    ├── main.rs            # エントリポイント、SDL2セットアップ、メインループ
    ├── gameboy.rs         # GameBoy構造体（CPU/Bus/PPU/Timerの統合）
    ├── cpu/
    │   ├── mod.rs         # CPU構造体、fetch-decode-execute、ALU演算、割り込み処理
    │   ├── registers.rs   # レジスタファイル（A,F,B,C,D,E,H,L,SP,PC）
    │   ├── opcodes.rs     # 通常オペコード 256個
    │   └── cb_opcodes.rs  # CB-prefixedオペコード 256個
    ├── bus.rs             # メモリバス（アドレス空間マッピング、DMA転送）
    ├── ppu.rs             # PPU（BG/ウィンドウ/スプライト描画）
    ├── timer.rs           # タイマー（DIV, TIMA, TMA, TAC）
    ├── interrupts.rs      # 割り込みコントローラ（IF, IE）
    └── cartridge.rs       # カートリッジ（ROMファイル読み込み）
```

## 各モジュールの実装内容

### 1. `cpu/registers.rs` - レジスタ
- 8bitレジスタ: A, F, B, C, D, E, H, L
- 16bitペアアクセサ: AF, BC, DE, HL, SP, PC
- Fレジスタのフラグ操作: Zero(bit7), Subtract(bit6), HalfCarry(bit5), Carry(bit4)
- DMGブート後の初期値をセット（PC=0x0100でブートROMスキップ）

### 2. `cpu/mod.rs` - CPU本体
- `step()`: 1命令実行してTサイクル数を返す
- 割り込み処理: IME確認 → 優先度判定 → PCスタック退避 → ベクタジャンプ（20サイクル）
- HALTモード: 割り込みペンディングで復帰
- EI遅延: `ime_pending`フラグで次命令後にIME有効化
- ALU演算メソッド: add, adc, sub, sbc, and, xor, or, cp, inc, dec

### 3. `cpu/opcodes.rs` - 通常オペコード（256個）
- **LD系**: レジスタ間、即値、メモリ(HL)、HL+/HL-、16bit LD、LDH
- **ALU**: ADD, ADC, SUB, SBC, AND, XOR, OR, CP（レジスタ/即値/(HL)）
- **INC/DEC**: 8bit、16bit、(HL)
- **ジャンプ**: JP, JR（条件付きZ/NZ/C/NC）
- **コール/リターン**: CALL, RET, RETI（条件付き）
- **スタック**: PUSH, POP（AF/BC/DE/HL）
- **ローテーション**: RLCA, RRCA, RLA, RRA
- **その他**: NOP, HALT, STOP, DI, EI, DAA, CPL, SCF, CCF, RST, ADD SP,r8, LD HL,SP+r8, LD (a16),SP
- **CB prefix**: 0xCBで`cb_opcodes::execute`にディスパッチ

### 4. `cpu/cb_opcodes.rs` - CBプレフィックスオペコード（256個）
- 構造的デコード: `opcode[7:6]`=操作群, `[5:3]`=ビット番号/サブ操作, `[2:0]`=レジスタ
- **ローテーション/シフト**: RLC, RRC, RL, RR, SLA, SRA, SWAP, SRL
- **ビットテスト**: BIT n,r（Zフラグセット、値は書き戻さない）
- **ビットリセット/セット**: RES n,r / SET n,r
- (HL)アクセスは16サイクル、レジスタは8サイクル

### 5. `bus.rs` - メモリバス
- 全アドレス空間のマッピング:

| アドレス | 用途 |
|----------|------|
| 0x0000-0x7FFF | カートリッジROM |
| 0x8000-0x9FFF | VRAM |
| 0xA000-0xBFFF | 外部RAM（未実装、0xFF返却） |
| 0xC000-0xDFFF | Work RAM |
| 0xE000-0xFDFF | Echo RAM（WRAMミラー） |
| 0xFE00-0xFE9F | OAM |
| 0xFF00 | ジョイパッド（スタブ） |
| 0xFF01-0xFF02 | シリアル通信（テストROM出力キャプチャ） |
| 0xFF04-0xFF07 | タイマー |
| 0xFF0F | IF（割り込みフラグ） |
| 0xFF10-0xFF3F | サウンド（スタブ） |
| 0xFF40-0xFF4B | PPUレジスタ |
| 0xFF46 | DMA転送 |
| 0xFF80-0xFFFE | HRAM |
| 0xFFFF | IE（割り込み許可） |

- シリアル出力: `0xFF02`に`0x81`書き込みで`serial_output`に蓄積（Blargg's test ROM対応）
- DMA転送: `0xFF46`書き込みでソースアドレスからOAMへ160バイトコピー

### 6. `ppu.rs` - PPU（描画処理）
- **スキャンラインベース描画**:
  - Mode 2 (OAM Search): 80サイクル
  - Mode 3 (Drawing): 172サイクル → `render_scanline()`呼び出し
  - Mode 0 (H-Blank): 204サイクル
  - Mode 1 (V-Blank): ライン144-153
  - 1フレーム = 154ライン × 456サイクル = 70224サイクル
- **背景タイル描画**: SCX/SCYスクロール、タイルデータ/タイルマップ選択、符号付きタイルID対応
- **ウィンドウ描画**: WX/WY座標に基づく描画
- **スプライト描画**: 8x8/8x16サイズ、X/Y反転、BG優先度、OBP0/OBP1パレット、1ライン最大10スプライト
- **レジスタ**: LCDC, STAT, SCY, SCX, LY, LYC, BGP, OBP0, OBP1, WY, WX
- **割り込み**: V-Blank、STAT（H-Blank/V-Blank/OAM/LYC一致）
- **フレームバッファ**: RGB24形式 160×144ピクセル、DMG風4色パレット

### 7. `timer.rs` - タイマー
- DIV: 内部16bitカウンタの上位8bit（毎Tサイクルインクリメント、書き込みで0リセット）
- TIMA/TMA/TAC: 立ち下がりエッジ検出によるTIMAインクリメント
- TAC周波数: 4096Hz / 262144Hz / 65536Hz / 16384Hz
- オーバーフロー時: TIMA=TMA + TIMER割り込み要求

### 8. `interrupts.rs` - 割り込みコントローラ
- 5つの割り込みソース（優先度順）:
  1. V-Blank (0x0040)
  2. LCD STAT (0x0048)
  3. Timer (0x0050)
  4. Serial (0x0058)
  5. Joypad (0x0060)
- `pending()`: IE & IF の最下位ビットから優先判定
- `acknowledge()`: 対応IFビットをクリア

### 9. `gameboy.rs` - GameBoy統合
- `run_frame()`: 70224サイクル分をループ実行
  - CPU `step()` → Timer `tick()` → PPU `tick()` を毎ステップ同期

### 10. `main.rs` - エントリポイント
- コマンドライン引数からROM読み込み
- SDL2ウィンドウ: 160×144 を3倍スケール (480×432)
- メインループ: フレーム実行 → RGB24テクスチャ転送 → 60fps制御
- シリアル出力をstderrに表示（テストROM結果確認用）
- ESCキーまたはウィンドウ閉じで終了

## ビルドと実行

```bash
cargo build          # ビルド
cargo run -- rom.gb  # ROM指定で実行
```

## 今後の課題（Phase 2以降）
- MBCサポート（MBC1, MBC3等）
- ジョイパッド入力
- サウンド（APU）
- セーブ機能（外部RAM永続化）
- タイミング精度の向上
