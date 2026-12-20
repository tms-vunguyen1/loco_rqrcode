# frozen_string_literal: true

# Records every QRCode.new input used by the gem's own test suite, so the
# upstream test cases become fixtures too (generate.rb replays them).
#
# Run: cd fixtures/ruby
#      git clone --depth 1 --branch v2.1.0 https://github.com/whomwah/rqrcode_core.git /tmp/rqrcode_core
#      bundle exec ruby record_upstream.rb /tmp/rqrcode_core
#
# Output: upstream_inputs.json (committed). Only inputs the Rust API can
# express are kept: String data or an Array of {data:, mode:} hashes, and the
# options size/max_size/level/mode with valid values.

require "json"

root = ARGV.fetch(0) { abort "usage: record_upstream.rb <rqrcode_core checkout>" }
out = File.expand_path("upstream_inputs.json", __dir__)

if ENV["RECORD_CHILD"]
  require "rqrcode_core"
  LEVELS = %w[l m q h].freeze
  MODES = %w[number alphanumeric byte_8bit].freeze

  def representable?(data, opts)
    return false unless opts.is_a?(Hash) && (opts.keys - %i[size max_size level mode]).empty?
    return false if opts.key?(:level) && !LEVELS.include?(opts[:level].to_s)
    return false if opts.key?(:mode) && !MODES.include?(opts[:mode].to_s)
    return false if %i[size max_size].any? { |k| opts.key?(k) && !(opts[k].is_a?(Integer) && opts[k] >= 1) }
    case data
    when String then true
    when Array
      data.all? { |s| s.is_a?(Hash) && s.keys.sort == %i[data mode] && s[:data].is_a?(String) && MODES.include?(s[:mode].to_s) }
    else false
    end
  end

  recorded = []
  RQRCodeCore::QRCode.prepend(Module.new do
    define_method(:initialize) do |data, *args|
      opts = args.last.is_a?(Hash) ? args.last : {}
      if representable?(data, opts)
        d = data.is_a?(String) ? {"hex" => data.unpack1("H*")} :
          {"segments" => data.map { |s| {"hex" => s[:data].unpack1("H*"), "mode" => s[:mode].to_s} }}
        recorded << d.merge("options" => opts.to_h { |k, v| [k.to_s, v.is_a?(Integer) ? v : v.to_s] })
      end
      super(data, *args)
    end
  end)

  at_exit { File.write(ENV["RECORD_OUT"], JSON.generate(recorded)) }
  require "minitest/autorun"
  $LOAD_PATH.unshift(File.join(root, "test"))
  Dir[File.join(root, "test/rqrcode_core/*_test.rb")].sort.each { |f| require f }
else
  tmp = "#{out}.tmp"
  ok = system({"RECORD_CHILD" => "1", "RECORD_OUT" => tmp}, RbConfig.ruby, __FILE__, root)
  inputs = JSON.parse(File.read(tmp)).uniq.sort_by(&:to_json)
  File.delete(tmp)
  File.write(out, JSON.pretty_generate(inputs) + "\n")
  puts "#{out}: #{inputs.size} unique inputs (upstream suite #{ok ? "passed" : "FAILED"})"
end
