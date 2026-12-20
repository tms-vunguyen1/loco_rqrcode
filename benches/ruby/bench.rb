# frozen_string_literal: true

# Same cases and same timing method as benches/compare.rs: calibrate a batch
# to ~100 ms, run 15 batches, report the median time per operation.
# Run: cd benches/ruby && bundle install && bundle exec ruby bench.rb

require "rqrcode"

URL = "https://github.com/tms-vunguyen1/loco_rqrcode"
BATCHES = 15
BATCH_TIME = 0.1

def now = Process.clock_gettime(Process::CLOCK_MONOTONIC)

def measure(name)
  n = 1
  loop do
    t = now
    n.times { yield }
    break if now - t >= BATCH_TIME
    n *= 2
  end
  per_op = Array.new(BATCHES) do
    t = now
    n.times { yield }
    (now - t) * 1e9 / n
  end.sort
  puts "#{name}\t#{per_op[BATCHES / 2].round}"
end

large = ("loco_rqrcode " * 80)[0, 1000]
puts "case\tns/op"
measure('new: "hello"') { RQRCode::QRCode.new("hello") }
measure("new: URL (45 B)") { RQRCode::QRCode.new(URL) }
measure("new: 1000 B, level L") { RQRCode::QRCode.new(large, level: :l) }
qr = RQRCode::QRCode.new(URL)
measure("to_s") { qr.to_s }
measure("as_ansi") { qr.as_ansi }
measure("as_html") { qr.as_html }
measure("as_svg (rect)") { qr.as_svg }
measure("as_svg (path)") { qr.as_svg(use_path: true) }
