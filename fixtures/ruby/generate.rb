# frozen_string_literal: true

# Generates the fixtures in ../cases from the real rqrcode gem.
# Run: cd fixtures/ruby && bundle exec ruby generate.rb
#
# Every case records the input exactly as the Rust tests will replay it and
# the output (or error) the gem produced. Inputs are deterministic (fixed seed),
# so re-running must give byte-identical files (checked by CI).

require "json"
require "stringio"
require "rqrcode"

OUT_DIR = File.expand_path("../cases", __dir__)
LEVELS = %i[l m q h].freeze
MODES = %i[number alphanumeric byte_8bit].freeze
ALNUM = RQRCodeCore::ALPHANUMERIC

def meta
  {
    "generator" => "fixtures/ruby/generate.rb",
    "ruby" => RUBY_VERSION,
    "rqrcode" => RQRCode::VERSION,
    "rqrcode_core" => RQRCodeCore::VERSION
  }
end

def write_fixture(name, cases)
  path = File.join(OUT_DIR, "#{name}.json")
  File.write(path, JSON.pretty_generate({"meta" => meta, "cases" => cases}) + "\n")
  puts "#{path}: #{cases.size} cases"
end

# Data is stored as hex (authoritative, survives non-UTF-8 bytes) plus a
# readable copy when the bytes are valid UTF-8.
def encode_data(str)
  h = {"hex" => str.unpack1("H*")}
  utf8 = str.dup.force_encoding(Encoding::UTF_8)
  h["text"] = utf8 if utf8.valid_encoding?
  h
end

def encode_input(data, options)
  input = if data.is_a?(Array)
    {"segments" => data.map { |s| encode_data(s[:data]).merge("mode" => s[:mode].to_s) }}
  else
    {"data" => encode_data(data)}
  end
  opts = options.transform_keys(&:to_s).transform_values { |v| v.is_a?(Symbol) ? v.to_s : v }
  input["options"] = opts
  input
end

def run_case(id, data, options = {})
  qr = RQRCode::QRCode.new(data, **options)
  core = qr.qrcode
  expected = {
    "version" => core.version,
    "module_count" => core.module_count,
    "mode" => core.mode.to_s,
    "multi_segment" => core.multi_segment?,
    "error_correction_level" => core.error_correction_level.to_s,
    "modules" => core.modules.map { |row| row.map { |m| m ? "1" : "0" }.join }
  }
  {"id" => id, "input" => encode_input(data, options), "expected" => expected}
rescue RQRCodeCore::QRCodeArgumentError, RQRCodeCore::QRCodeRunTimeError => e
  kind = e.is_a?(RQRCodeCore::QRCodeArgumentError) ? "Argument" : "RunTime"
  {"id" => id, "input" => encode_input(data, options), "error" => {"kind" => kind, "message" => e.message}}
end

def sample_string(mode, length, rng)
  case mode
  when :number then Array.new(length) { rng.rand(10).to_s }.join
  when :alphanumeric then Array.new(length) { ALNUM[rng.rand(ALNUM.size)] }.join
  else Array.new(length) { (97 + rng.rand(26)).chr }.join # lowercase -> byte mode
  end
end

# Largest data length whose estimated size still selects `version`
# (mirrors QRCode#minimum_version: size_bits < QRMAXBITS).
def capacity(mode, level, version)
  max_bits = RQRCodeCore::QRMAXBITS[level][version - 1]
  n = 0
  n += 1 while RQRCodeCore::QRSegment.new(data: "a" * (n + 1), mode: mode).size(version) < max_bits
  n
end

# Group 1: every version x level x mode at full capacity, plus overflow cases.
def grid
  rng = Random.new(1)
  cases = []
  (1..40).each do |v|
    LEVELS.each do |level|
      MODES.each do |mode|
        n = capacity(mode, level, v)
        full = sample_string(mode, n, rng)
        over = full + sample_string(mode, 1, rng)
        base = "v#{v}-#{level}-#{mode}"
        cases << run_case("#{base}-full", full, level: level, mode: mode)
        cases << run_case("#{base}-over-size", over, level: level, mode: mode, size: v)
        cases << run_case("#{base}-over-max_size", over, level: level, mode: mode, max_size: v)
      end
    end
  end
  cases
end

# Group 1b: explicit size, data lengths from the estimated capacity up to the
# first overflow, so the real end-of-data boundaries (terminator, padding,
# "code length overflow") are all hit.
def fit
  rng = Random.new(3)
  cases = []
  [1, 2, 9, 10, 26, 27, 40].each do |v|
    LEVELS.each do |level|
      MODES.each do |mode|
        n = capacity(mode, level, v)
        data = sample_string(mode, n, rng)
        loop do
          c = run_case("fit-v#{v}-#{level}-#{mode}-#{data.bytesize}", data, level: level, mode: mode, size: v)
          cases << c
          break if c["error"]
          data += sample_string(mode, 1, rng)
        end
      end
    end
  end
  cases
end

# Group 2: seeded random strings of mixed kinds, auto mode.
def random
  rng = Random.new(2)
  vietnamese = "Tiếng Việt có dấu: ăâđêôơư ẠẢÃÀÁ ỆỄỂ"
  emoji = "😀🚀✨🇻🇳👍🏽"
  kinds = %i[ascii digits alnum utf8 emoji binary]
  Array.new(500) do |i|
    kind = kinds[i % kinds.size]
    len = (rng.rand < 0.85) ? rng.rand(0..120) : rng.rand(121..900)
    data = case kind
    when :ascii then Array.new(len) { (32 + rng.rand(95)).chr }.join
    when :digits then sample_string(:number, len, rng)
    when :alnum then sample_string(:alphanumeric, len, rng)
    when :utf8 then Array.new(len) { vietnamese[rng.rand(vietnamese.size)] }.join
    when :emoji then Array.new([len / 4, 1].max) { emoji[rng.rand(emoji.size)] }.join
    when :binary then Array.new(len) { rng.rand(256).chr }.join.b
    end
    options = {}
    options[:level] = LEVELS[rng.rand(4)] if rng.rand < 0.75
    run_case("random-#{i}-#{kind}", data, options)
  end
end

# Group 4: segments, explicit sizes, mode mismatches and other edges.
def edge
  [
    run_case("empty", ""),
    run_case("empty-byte", "", mode: :byte_8bit),
    run_case("empty-alnum", "", mode: :alphanumeric),
    run_case("default-hello", "hello world"),
    run_case("readme-example", "https://kyan.com"),
    run_case("level-string", "hello", level: "m"),
    run_case("upper-auto-alnum", "HELLO WORLD"),
    run_case("digits-forced-byte", "0123456789", mode: :byte_8bit),
    run_case("digits-forced-alnum", "0123456789", mode: :alphanumeric),
    run_case("alnum-forced-number", "ABC", mode: :number),
    run_case("lower-forced-alnum", "abc", mode: :alphanumeric),
    run_case("lower-forced-number", "abc", mode: :number),
    run_case("size-explicit-small", "hi", size: 1),
    run_case("size-explicit-large", "hi", size: 10, level: :l),
    run_case("size-explicit-40", "hi", size: 40),
    run_case("size-over-40", "hi", size: 41),
    run_case("size-over-max_size", "hi", size: 5, max_size: 4),
    run_case("max_size-small-ok", "hi", max_size: 1),
    run_case("size-too-small", "hello world, this does not fit", size: 1),
    run_case("segments-two", [{data: "foo", mode: :byte_8bit}, {data: "BAR1", mode: :alphanumeric}]),
    run_case("segments-three", [{data: "12345", mode: :number}, {data: "ABC", mode: :alphanumeric}, {data: "xyz", mode: :byte_8bit}], level: :l),
    run_case("segments-single", [{data: "hello", mode: :byte_8bit}]),
    run_case("segments-size", [{data: "foo", mode: :byte_8bit}, {data: "1234", mode: :number}], size: 3, level: :q),
    run_case("segments-bad-mode-data", [{data: "abc", mode: :number}]),
    run_case("segments-utf8", [{data: "Việt", mode: :byte_8bit}, {data: "42", mode: :number}])
  ]
end

# Upstream: every input used by the gem's own test suite (record_upstream.rb).
def decode_data(hex)
  s = [hex].pack("H*")
  utf8 = s.dup.force_encoding(Encoding::UTF_8)
  utf8.valid_encoding? ? utf8 : s
end

def upstream
  inputs = JSON.parse(File.read(File.expand_path("upstream_inputs.json", __dir__)))
  inputs.each_with_index.map do |input, i|
    data = if input["segments"]
      input["segments"].map { |s| {data: decode_data(s["hex"]), mode: s["mode"].to_sym} }
    else
      decode_data(input["hex"])
    end
    options = input["options"].to_h { |k, v| [k.to_sym, %w[level mode].include?(k) ? v.to_sym : v] }
    run_case("upstream-#{i}", data, options)
  end
end

# Group 3: renderers. Options are encoded so Rust can rebuild them exactly:
# a colour is {"hex"=>...} (Ruby String) or {"named"=>...} (Ruby Symbol),
# svg_attributes is an ordered list of [key, value] pairs.
def encode_render_options(options)
  options.to_h do |k, v|
    v = case k
    when :color, :fill then v.is_a?(Symbol) ? {"named" => v.to_s} : {"hex" => v}
    when :svg_attributes then v.map { |ak, av| [ak.to_s, av.to_s] }
    else v
    end
    [k.to_s, v]
  end
end

def decode_render_options(options)
  options.to_h do |k, v|
    v = case k
    when "color", "fill" then v["named"] ? v["named"].to_sym : v["hex"]
    when "svg_attributes" then v.to_h
    else v
    end
    [k.to_sym, v]
  end
end

def render_case(id, data, qr_options, method, options)
  qr = RQRCode::QRCode.new(data, **qr_options)
  output = options.empty? ? qr.public_send(method) : qr.public_send(method, **options)
  {"id" => id, "input" => encode_input(data, qr_options), "method" => method.to_s,
   "options" => encode_render_options(options), "expected" => output}
end

RENDER_OPTIONS = {
  to_s: [
    {}, {dark: "#"}, {light: "."}, {dark: "q", light: "n"}, {dark: "██", light: "  "},
    {quiet_zone_size: 1}, {quiet_zone_size: 4, light: "."}, {dark: "ab", light: "c", quiet_zone_size: 2},
    {dark: "x", light: "", quiet_zone_size: 0}
  ],
  as_ansi: [
    {}, {quiet_zone_size: 0}, {quiet_zone_size: 1}, {fill_character: "#"},
    {fill_character: "m"}, {fill_character: "4"}, {fill_character: "[4"}, {fill_character: ""},
    {light: "L", dark: "D"}, {light: "\e[107m", dark: "\e[30m", fill_character: "██", quiet_zone_size: 2}
  ],
  as_html: [{}],
  as_svg: [
    {}, {module_size: 1}, {module_size: 5}, {module_size: 0}, {offset: 10}, {offset_x: 7},
    {offset_y: 9}, {offset: 10, offset_x: 3}, {offset: -4}, {fill: "fff"}, {fill: :white},
    {color: "f00"}, {color: :red}, {shape_rendering: "geometricPrecision"}, {standalone: false},
    {standalone: true}, {viewbox: true}, {viewbox: false}, {use_path: true}, {use_path: false},
    {use_path: true, offset_x: 5, offset_y: 6, module_size: 3, color: :blue, fill: "eee"},
    {svg_attributes: {id: "qr", class: "a b", "data-n" => 5}},
    {viewbox: true, fill: "ccc", offset: 2, svg_attributes: {role: "img"}, standalone: false}
  ]
}.freeze

def render
  inputs = [["a", {}], ["ansi", {}], ["html", {}], ["test", {}], ["https://kyan.com", {}],
    ["HELLO WORLD", {level: :l}], ["x" * 150, {level: :q}]]
  cases = []
  inputs.each_with_index do |(data, qr_options), i|
    RENDER_OPTIONS.each do |method, list|
      list.each_with_index do |options, j|
        cases << render_case("render-#{i}-#{method}-#{j}", data, qr_options, method, options)
      end
    end
  end
  # Large and varied codes: the path tracer and to_s on every version size.
  rng = Random.new(4)
  [1, 5, 10, 20, 27, 40].each do |v|
    data = sample_string(:byte_8bit, rng.rand(1..15), rng)
    cases << render_case("render-v#{v}-to_s", data, {size: v, level: :l}, :to_s, {})
    cases << render_case("render-v#{v}-path", data, {size: v, level: :l}, :as_svg, {use_path: true})
  end
  30.times do |i|
    data = Array.new(rng.rand(1..60)) { (32 + rng.rand(95)).chr }.join
    cases << render_case("render-random-#{i}-path", data, {}, :as_svg, {use_path: true, module_size: 1})
  end
  cases
end

# Upstream renders: every renderer call in rqrcode's own spec suite.
def upstream_render
  inputs = JSON.parse(File.read(File.expand_path("upstream_renders.json", __dir__)))
  inputs.each_with_index.map do |input, i|
    qr_options = input["options"].to_h { |k, v| [k.to_sym, %w[level mode].include?(k) ? v.to_sym : v] }
    render_case("upstream-render-#{i}", decode_data(input["hex"]), qr_options,
      input["method"].to_sym, decode_render_options(input["render_options"]))
  end
end

# Group 5: as_png. as_png returns a ChunkyPNG::Image, so the image is compared
# exactly: width, height and the SHA-256 of its pixels (RGBA, big-endian u32).
# The encoded PNG (png.to_s, and the file written by `file:`) is compared after
# decoding, since only the pixels it decodes to are promised to match.
# Colours are {"str"=>...} (String), {"int"=>...} (Integer) or {"array"=>[...]}.
require "digest"
require "tmpdir"

def pixels_digest(img)
  {"width" => img.width, "height" => img.height,
   "sha256" => Digest::SHA256.hexdigest(img.pixels.pack("N*")),
   "colors" => img.pixels.uniq.sort.map { |c| format("%08x", c) }}
end

def encode_png_color(v)
  case v
  when Integer then {"int" => v}
  when Array then {"array" => v.map { |e| encode_png_color(e) }}
  else {"str" => v.to_s}
  end
end

def decode_png_color(v)
  return v["int"] if v.key?("int")
  return v["array"].map { |e| decode_png_color(e) } if v.key?("array")
  v["str"]
end

def encode_png_options(options)
  options.to_h { |k, v| [k.to_s, %i[color fill].include?(k) ? encode_png_color(v) : v] }
end

def decode_png_options(options)
  options.to_h { |k, v| [k.to_sym, %w[color fill].include?(k) ? decode_png_color(v) : v] }
end

PNG_TMP = File.expand_path("png-fixture-tmp.png", Dir.tmpdir)

def png_case(id, data, qr_options, options, file: false)
  c = {"id" => id, "input" => encode_input(data, qr_options), "options" => encode_png_options(options), "file" => file}
  qr = RQRCode::QRCode.new(data, **qr_options)
  opts = file ? options.merge(file: PNG_TMP) : options
  img = opts.empty? ? qr.as_png : qr.as_png(**opts)
  c["image"] = pixels_digest(img)
  # A 0x0 image encodes, but ChunkyPNG (like most decoders) refuses to read it back.
  decodable = img.width > 0 && img.height > 0
  c["to_s"] = decodable ? pixels_digest(ChunkyPNG::Image.from_blob(img.to_s)) : nil
  c["saved"] = decodable ? pixels_digest(ChunkyPNG::Image.from_file(PNG_TMP)) : nil if file
  c
rescue ArgumentError, ZeroDivisionError => e
  c.merge("error" => {"kind" => "Png", "message" => e.message})
end

PNG_OPTIONS = [
  {}, {size: 120}, {size: 300}, {size: 57}, {size: 10}, {size: 0}, {size: 200, border_modules: 0},
  {size: 120, border_modules: 1}, {border_modules: 2}, {module_px_size: 1}, {module_px_size: 3, border_modules: 2},
  {border: 10}, {color: "red"}, {fill: "#ff0", color: "0x112233"}, {color: "000"}, {color: "123456"},
  {color: "fff", fill: "000"}, {color: "Light Blue @ 0.5"}, {color: "dark_slate_gray"}, {color: "#abcdef80"},
  {color: ["red", 128]}, {color: [10, 20, 30]}, {color: [10, 20, 30, 40]}, {color: 0x123456ff},
  {fill: ["#0f0", 0]}, {size: 120, color: "navy", fill: "ivory"},
  {resize_exactly_to: 300}, {resize_exactly_to: 50}, {resize_exactly_to: 174}, {resize_gte_to: 200},
  {resize_gte_to: 0}, {resize_gte_to: 200, resize_exactly_to: 99}, {size: 120, resize_exactly_to: 50},
  {resize_exactly_to: 0}, {color: "nope"}, {fill: "#12"}, {color: "transparent"}, {color: ""},
  {fill: "nope1", color: "nope2"}
].freeze

def png
  inputs = [["hi", {}], ["https://kyan.com", {}], ["x" * 150, {level: :q}], ["HELLO", {size: 10, level: :l}]]
  cases = []
  inputs.each_with_index do |(data, qr_options), i|
    PNG_OPTIONS.each_with_index do |options, j|
      cases << png_case("png-#{i}-#{j}", data, qr_options, options)
    end
  end
  # Nearest-neighbour resize, down and up, around the natural size (174 px for "hi").
  [1, 2, 7, 21, 50, 100, 173, 174, 175, 250, 348, 500, 1000].each do |n|
    cases << png_case("png-resize-#{n}", "hi", {}, {resize_exactly_to: n})
  end
  # `file:` always writes 1-bit grayscale, whatever the colours.
  [{}, {size: 120}, {color: "red"}, {color: "#888"}, {color: "blue", fill: "yellow"},
    {color: ["red", 0]}, {fill: "000"}, {resize_exactly_to: 77}].each_with_index do |options, j|
    cases << png_case("png-file-#{j}", "https://kyan.com", {}, options, file: true)
  end
  cases
end

def upstream_png
  inputs = JSON.parse(File.read(File.expand_path("upstream_pngs.json", __dir__)))
  inputs.each_with_index.map do |input, i|
    qr_options = input["options"].to_h { |k, v| [k.to_sym, %w[level mode].include?(k) ? v.to_sym : v] }
    png_case("upstream-png-#{i}", decode_data(input["hex"]), qr_options,
      decode_png_options(input["png_options"]), file: input["file"])
  end
end

# checked? out of range: the only checked? behaviour not covered by `modules`.
def checked
  core = RQRCode::QRCode.new("hello").qrcode
  n = core.module_count
  [[0, 0], [n - 1, n - 1], [n, 0], [0, n], [-1, 0], [0, -1]].map do |row, col|
    c = {"id" => "checked-#{row}-#{col}", "input" => encode_input("hello", {}), "row" => row, "col" => col}
    begin
      c["expected"] = core.checked?(row, col)
    rescue RQRCodeCore::QRCodeRunTimeError => e
      c["error"] = {"kind" => "RunTime", "message" => e.message}
    end
    c
  end
end

# README: every ```ruby block must run against the pinned gem, and each
# `expr # => value` comment must hold. Fails generation otherwise.
def check_readme
  readme = File.read(File.expand_path("../../README.md", __dir__))
  blocks = readme.scan(/^```ruby\n(.*?)^```$/m).map(&:first)
  checks = 0
  blocks.each_with_index do |code, i|
    code = code.gsub(/^(\s*)(.+?)\s+# => (.+)$/) do
      checks += 1
      "#{$1}(__v = (#{$2})).inspect == #{$3.strip.inspect} or raise %(README ruby block #{i}: \#{__v.inspect} != #{$3.strip})"
    end
    out, $stdout = $stdout, StringIO.new # README examples may print
    begin
      Object.new.instance_eval(code, "README ruby block #{i}")
    ensure
      $stdout = out
    end
  end
  puts "README: #{blocks.size} ruby blocks, #{checks} `# =>` checks passed"
end

only = ARGV.first # e.g. `ruby generate.rb png` regenerates only the png* fixtures
run = ->(name, &blk) { write_fixture(name, blk.call) if only.nil? || name.start_with?(only) }
check_readme if only.nil?
run.call("core_grid") { grid }
run.call("core_fit") { fit }
run.call("core_random") { random }
run.call("core_edge") { edge }
run.call("core_checked") { checked }
run.call("core_upstream") { upstream }
run.call("render") { render }
run.call("render_upstream") { upstream_render }
run.call("png") { png }
run.call("png_upstream") { upstream_png } if File.exist?(File.expand_path("upstream_pngs.json", __dir__))
