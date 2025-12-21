`timescale 1ns / 1ps

module d1a_tb;

    // Parameters
    localparam CLK_PERIOD = 10;

    // Testbench signals
    reg clk;
    reg rst;
    reg valid_instr;
    reg is_L;
    reg [15:0] steps;

    // DUT output
    wire [31:0] zero_count;

    // Instantiate the design under test (DUT)
    d1a uut (
        .clk(clk),
        .rst(rst),
        .valid_instr(valid_instr),
        .is_L(is_L),
        .steps(steps),
        .zero_count(zero_count)
    );

    // Clock generator
    initial begin
        clk = 0;
        forever #(CLK_PERIOD/2) clk = ~clk;
    end

    // Task to process an input file
    task process_file;
        input string filename;
        integer fd, ret;
        reg [7:0] direction;
        integer steps_val;

        begin
            fd = $fopen(filename, "r");
            if (fd == 0) begin
                $display("Error: Could not open file %s", filename);
                $finish;
            end

            // Reading file line by line
            while (!$feof(fd)) begin
                // Use $fscanf to parse the character and number from each line
                ret = $fscanf(fd, "%c%d\n", direction, steps_val);
                if (ret == 2) begin
                    @(posedge clk);
                    is_L <= (direction == "L");
                    steps <= steps_val;
                    valid_instr <= 1;
                    @(posedge clk);
                    valid_instr <= 0;
                end
            end
            $fclose(fd);
        end
    endtask

    // Main test sequence
    initial begin
        $dumpfile("d1a_tb.vcd");
        $dumpvars(0, uut);
        $display("Starting d1a testbench...");

        // ===============================================
        // Test case 1: tests/d1-s.txt
        // ===============================================
        $display("Running test case 1: tests/d1-s.txt");
        // Reset the DUT
        rst = 1;
        valid_instr = 0;
        is_L = 0;
        steps = 0;
        #(CLK_PERIOD * 2);
        rst = 0;
        #(CLK_PERIOD);

        // Process the file
        process_file("tests/d1-s.txt");

        // Wait a cycle for the last instruction to be processed
        #(CLK_PERIOD);

        // Check the result
        if (zero_count == 3) begin
            $display("PASS: Test case 1 (tests/d1-s.txt). Expected 3, got %d", zero_count);
        end else begin
            $error("FAIL: Test case 1 (tests/d1-s.txt). Expected 3, got %d", zero_count);
        end
        #CLK_PERIOD;

        // ===============================================
        // Test case 2: tests/d1.txt
        // ===============================================
        $display("Running test case 2: tests/d1.txt");
        // Reset the DUT
        rst = 1;
        #(CLK_PERIOD * 2);
        rst = 0;
        #(CLK_PERIOD);

        // Process the file
        process_file("tests/d1.txt");

        // Wait a cycle for the last instruction to be processed
        #(CLK_PERIOD);

        // Check the result
        if (zero_count == 1023) begin
            $display("PASS: Test case 2 (tests/d1.txt). Expected 1023, got %d", zero_count);
        end else begin
            $error("FAIL: Test case 2 (tests/d1.txt). Expected 1023, got %d", zero_count);
        end
        #CLK_PERIOD;

        // End simulation
        $display("All tests finished.");
        $finish;
    end

endmodule
