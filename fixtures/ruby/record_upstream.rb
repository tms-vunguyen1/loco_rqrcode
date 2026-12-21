# frozen_string_literal: true

# Records the inputs used by the gems' own test suites, so the upstream test
# cases become fixtures too (generate.rb replays them against the real gem).
#
# Run: cd fixtures/ruby
#      git clone --depth 1 --branch v2.1.0 https://github.com/whomwah/rqrcode_core.git /tmp/rqrcode_core
#      git clone --depth 1 --branch v3.2.0 https://github.com/whomwah/rqrcode.git /tmp/rqrcode
#      bundle exec ruby record_upstream.rb /tmp/rqrcode_core   # -> upstream_inputs.json
#      bundle exec ruby record_upstream.rb /tmp/rqrcode        # -> upstream_renders.json
#
# rqrcode_core (minitest, test/): records every QRCode.new input.
# rqrcode (rspec, spec/): records every to_s/as_ansi/as_html/as_svg call.
# Only inputs the Rust API can express are kept.

require "json"

root = ARGV.fetch(0) { abort "usage: record_upstream.rb <rqrcode_core or rqrcode checkout>" }
core_suite = Dir.exist?(File.join(root, "test"))
out = File.expand_path(core_suite ? "upstream_inputs.json" : "upstream_renders.json", __dir__)

if ENV["RECORD_CHILD"]
  require "rqrcode"
  LEVELS = %w[l m q h].freeze
  MODES = %w[number alphanumeric byte_8bit].freeze
  RENDER_KEYS = {
    to_s: {dark: String, light: String, quiet_zone_size: Integer},
    as_ansi: {light: String, dark: String, fill_character: String, quiet_zone_size: Integer},
    as_html: {},
    as_svg: {offset: Integer, offset_x: Integer, offset_y: Integer, fill: [String, Symbol],
             color: [String, Symbol], module_size: Integer, shape_rendering: String,
             standalone: [TrueClass, FalseClass], use_path: [TrueClass, FalseClass],
             viewbox: [TrueClass, FalseClass], svg_attributes: Hash}
  }.freeze

  def qr_options_ok?(opts)
    return false unless opts.is_a?(Hash) && (opts.keys - %i[size max_size level mode]).empty?
    return false if opts.key?(:level) && !LEVELS.include?(opts[:level].to_s)
    return false if opts.key?(:mode) && !MODES.include?(opts[:mode].to_s)
    %i[size max_size].none? { |k| opts.key?(k) && !(opts[k].is_a?(Integer) && opts[k] >= 1) }
  end

  def data_ok?(data)
    case data
    when String then true
    when Array
      data.all? { |s| s.is_a?(Hash) && s.keys.sort == %i[data mode] && s[:data].is_a?(String) && MODES.include?(s[:mode].to_s) }
    else false
    end
  end

  def encode_qr_options(opts)
    opts.to_h { |k, v| [k.to_s, v.is_a?(Integer) ? v : v.to_s] }
  end

  def render_options_ok?(method, opts)
    allowed = RENDER_KEYS.fetch(method)
    opts.all? do |k, v|
      types = Array(allowed[k])
      next false if types.empty? || types.none? { |t| v.is_a?(t) }
      next true unless k == :module_size || k == :quiet_zone_size
      v >= 0
    end
  end

  # Same encoding as generate.rb: String, Integer or Array (of those).
  def encode_png_color(v)
    case v
    when Integer then {"int" => v}
    when Array then {"array" => v.map { |e| encode_png_color(e) }}
    else {"str" => v.to_s}
    end
  end

  def encode_render_options(opts)
    opts.to_h do |k, v|
      v = case k
      when :color, :fill then v.is_a?(Symbol) ? {"named" => v.to_s} : {"hex" => v}
      when :svg_attributes then v.map { |ak, av| [ak.to_s, av.to_s] }
      else v
      end
      [k.to_s, v]
    end
  end

  recorded = []
  pngs = []

  # as_png options the Rust port can express. false/nil values are dropped
  # (they act as the defaults) as long as another real key keeps the sizing
  # choice the same; color_mode/bit_depth only at the `file:` defaults.
  PNG_KEYS = %i[fill color size border_modules module_px_size resize_exactly_to resize_gte_to border file compression].freeze

  def png_color_ok?(v)
    case v
    when String, Integer then true
    when Array then v.size.between?(2, 4) && v.all? { |e| e.is_a?(Integer) || e.is_a?(String) }
    else false
    end
  end

  def png_options(opts)
    rest = opts.reject { |_, v| v.nil? || v == false }
    return nil if rest.empty? && !opts.empty?
    return nil unless rest.delete(:color_mode).then { |m| m.nil? || m == ChunkyPNG::COLOR_GRAYSCALE }
    return nil unless rest.delete(:bit_depth).then { |d| d.nil? || d == 1 }
    return nil unless (rest.keys - PNG_KEYS).empty?
    return nil unless %i[color fill].all? { |k| !rest.key?(k) || png_color_ok?(rest[k]) }
    return nil unless %i[size border_modules module_px_size resize_exactly_to resize_gte_to border compression]
      .all? { |k| !rest.key?(k) || (rest[k].is_a?(Integer) && rest[k] >= 0) }
    file = rest.key?(:file)
    return nil if file && !rest[:file].is_a?(String)
    rest.delete(:file)
    [rest, file]
  end
  dropped = Hash.new { |h, k| h[k] = [] } # reason => unique call descriptions
  if core_suite
    RQRCodeCore::QRCode.prepend(Module.new do
      define_method(:initialize) do |data, *args|
        opts = args.last.is_a?(Hash) ? args.last : {}
        unless data_ok?(data) && qr_options_ok?(opts)
          reason = data_ok?(data) ? "options not expressible" : "data not expressible (#{data.class})"
          dropped[reason] << [data, opts].inspect[0, 120]
        end
        if data_ok?(data) && qr_options_ok?(opts)
          d = data.is_a?(String) ? {"hex" => data.unpack1("H*")} :
            {"segments" => data.map { |s| {"hex" => s[:data].unpack1("H*"), "mode" => s[:mode].to_s} }}
          recorded << d.merge("options" => encode_qr_options(opts))
        end
        super(data, *args)
      end
    end)
  else
    RQRCode::QRCode.prepend(Module.new do
      define_method(:initialize) do |data, *args|
        opts = args.last.is_a?(Hash) ? args.last : {}
        @__recorded_input = [data, opts] if data.is_a?(String) && qr_options_ok?(opts)
        dropped["QRCode.new not expressible"] << [data, opts].inspect[0, 120] unless @__recorded_input
        super(data, *args)
      end

      define_method(:as_png) do |*args, **kw|
        opts = args.last.is_a?(Hash) ? args.last.merge(kw) : kw
        if @__recorded_input
          expressible = png_options(opts)
          if expressible
            data, qr_opts = @__recorded_input
            png_opts, file = expressible
            pngs << {"hex" => data.unpack1("H*"), "options" => encode_qr_options(qr_opts), "file" => file,
                     "png_options" => png_opts.to_h { |k, v| [k.to_s, %i[color fill].include?(k) ? encode_png_color(v) : v] }}
          else
            dropped["as_png options not expressible"] << opts.inspect[0, 120]
          end
        end
        super(*args, **kw)
      end

      RENDER_KEYS.each_key do |method|
        define_method(method) do |*args, **kw|
          opts = args.last.is_a?(Hash) ? args.last.merge(kw) : kw
          if @__recorded_input && !render_options_ok?(method, opts)
            dropped["#{method} options not expressible"] << opts.inspect[0, 120]
          end
          if @__recorded_input && render_options_ok?(method, opts)
            data, qr_opts = @__recorded_input
            recorded << {"hex" => data.unpack1("H*"), "options" => encode_qr_options(qr_opts),
                         "method" => method.to_s, "render_options" => encode_render_options(opts)}
          end
          super(*args, **kw)
        end
      end
    end)
  end

  at_exit do
    File.write(ENV["RECORD_OUT"], JSON.generate(recorded))
    File.write(ENV["RECORD_OUT_PNG"], JSON.generate(pngs)) if ENV["RECORD_OUT_PNG"]
    dropped.each do |reason, calls|
      calls = calls.uniq
      warn "dropped #{calls.size} unique: #{reason}"
      calls.first(5).each { |c| warn "  #{c}" }
    end
  end
  if core_suite
    require "minitest/autorun"
    $LOAD_PATH.unshift(File.join(root, "test"))
    Dir[File.join(root, "test/rqrcode_core/*_test.rb")].sort.each { |f| require f }
  else
    require "rspec/core"
    $LOAD_PATH.unshift(File.join(root, "spec"))
    exit RSpec::Core::Runner.run(Dir[File.join(root, "spec/rqrcode/*_spec.rb")].sort)
  end
else
  outs = {"RECORD_OUT" => out}
  outs["RECORD_OUT_PNG"] = File.expand_path("upstream_pngs.json", __dir__) unless core_suite
  env = outs.to_h { |k, path| [k, "#{path}.tmp"] }
  ok = system({"RECORD_CHILD" => "1"}.merge(env), RbConfig.ruby, __FILE__, root)
  outs.each do |k, path|
    inputs = JSON.parse(File.read(env[k])).uniq.sort_by(&:to_json)
    File.delete(env[k])
    File.write(path, JSON.pretty_generate(inputs) + "\n")
    puts "#{path}: #{inputs.size} unique inputs (upstream suite #{ok ? "passed" : "FAILED"})"
  end
end
