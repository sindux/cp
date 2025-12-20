`timescale 1ns / 1ps

module d1a_tb;

    // Inputs
    reg clk;
    reg rst;
    reg valid_instr;
    reg is_L;
    reg [15:0] steps;

    // Outputs
    wire [31:0] zero_count;

    // Instantiate the Unit Under Test (UUT)
    d1a uut (
        .clk(clk),
        .rst(rst),
        .valid_instr(valid_instr),
        .is_L(is_L),
        .steps(steps),
        .zero_count(zero_count)
    );

    // Clock generation
    initial begin
        clk = 0;
        forever #5 clk = ~clk;
    end

    // Task to apply an instruction
    task apply_instr;
        input       direction;
        input [15:0] num_steps;
        begin
            @(posedge clk);
            is_L = (direction == "L");
            steps = num_steps;
            valid_instr = 1;
            @(posedge clk);
            valid_instr = 0;
        end
    endtask

    // Main test sequence
    initial begin
        // File handling
        integer file;
        reg [8*32-1:0] line;
        reg [8*1-1:0] direction;
        integer num_steps;
        integer count;

        // Reset
        rst = 1;
        valid_instr = 0;
        is_L = 0;
        steps = 0;
        #20;
        rst = 0;
        #5;

        // Open test data file
        file = $fopen("tests/d1-s.txt", "r");
        if (file == 0) begin
            $display("Error: Could not open test file.");
            $finish;
        end

        // Read and process file line by line
        while (!$feof(file)) begin
            count = $fscanf(file, "%c%d\n", direction, num_steps);
            if (count == 2) begin
                apply_instr(direction, num_steps);
            end
        end

        $fclose(file);

        #10;

        // Check the result
        if (zero_count == 3) begin
            $display("Test passed! zero_count = %d", zero_count);
        end else begin
            $display("Test failed! Expected zero_count = 3, but got %d", zero_count);
        end

        $finish;
    end

endmodule
`